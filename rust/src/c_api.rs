//! C ABI used directly by C or through the C++ facade. Its headers define the caller's ownership contract.

use std::{
    ffi::{c_char, c_void, CStr},
    io,
    panic::{catch_unwind, AssertUnwindSafe},
    ptr, slice,
    sync::{Arc, Mutex, MutexGuard},
    time::Duration,
};

use nng::ffi::nng_socket;
use crate::{
    default_ipc_directory, AioWorker, OutputCallback, PublishHandler, RequestHandler,
    ResponseHandler, SubscribeHandler, WorkerType,
};

type Callback = Option<unsafe extern "C" fn(*mut c_void, *const u8, usize, *mut *mut u8, *mut usize)>;

struct ForeignCallback {
    function: Callback,
    context: *mut c_void,
}

// The caller owns the callback context until stop/release and synchronizes shared access.
unsafe impl Send for ForeignCallback {}
unsafe impl Sync for ForeignCallback {}

struct Payload(*mut u8);

impl Drop for Payload {
    fn drop(&mut self) {
        // SAFETY: The foreign callback transfers a malloc-owned buffer.
        unsafe { libc::free(self.0.cast()) };
    }
}

impl ForeignCallback {
    fn call(&self, bytes: &[u8]) -> Option<Vec<u8>> {
        let function = self.function?;
        let mut payload = Payload(ptr::null_mut());
        let mut size = 0;
        // SAFETY: The callback is invoked with valid message and output storage.
        unsafe { function(self.context, bytes.as_ptr(), bytes.len(), &mut payload.0, &mut size) };
        if payload.0.is_null() || size == 0 || size > isize::MAX as usize {
            return None;
        }
        // SAFETY: The callback contract supplies size initialized bytes.
        Some(unsafe { slice::from_raw_parts(payload.0, size) }.to_vec())
    }
}

fn callback(function: Callback, context: *mut c_void) -> Option<OutputCallback> {
    function?;
    let callback = ForeignCallback { function, context };
    Some(Arc::new(move |bytes| callback.call(bytes)))
}

fn guarded<T>(operation: impl FnOnce() -> io::Result<T>) -> Option<T> {
    match catch_unwind(AssertUnwindSafe(operation)) {
        Ok(Ok(value)) => Some(value),
        Ok(Err(error)) => {
            eprintln!("nngipc: {error}");
            None
        }
        Err(_) => None,
    }
}

pub struct Handle<T>(Mutex<Option<T>>);

impl<T> Handle<T> {
    fn lock(&self) -> io::Result<MutexGuard<'_, Option<T>>> {
        self.0.lock().map_err(|_| io::Error::other("IPC handle lock poisoned"))
    }
}

unsafe fn use_handle<T>(handle: *mut Handle<T>, operation: impl FnOnce(&mut T) -> io::Result<()>) -> bool {
    guarded(|| {
        let handle = handle.as_ref().ok_or(io::ErrorKind::InvalidInput)?;
        let mut slot = handle.lock()?;
        operation(slot.as_mut().ok_or(io::ErrorKind::WouldBlock)?)
    }).is_some()
}

// A lifecycle operation can wait for a callback. Move the handler out while
// it runs so a callback that tries another operation can return immediately.
unsafe fn use_lifecycle<T>(
    handle: *mut Handle<T>,
    operation: impl FnOnce(&mut T) -> io::Result<()>,
) -> bool {
    guarded(|| {
        let handle = handle.as_ref().ok_or(io::ErrorKind::InvalidInput)?;
        let mut value = handle.lock()?.take()
            .ok_or(io::ErrorKind::WouldBlock)?;
        let result = guarded(|| operation(&mut value));
        *handle.lock()? = Some(value);
        Ok(result.is_some())
    }).unwrap_or(false)
}

unsafe fn destroy<T>(handle: *mut Handle<T>) {
    if !handle.is_null() {
        let _ = guarded(|| {
            drop(Box::from_raw(handle));
            Ok(())
        });
    }
}

fn create<T>(operation: impl FnOnce() -> io::Result<T>) -> *mut Handle<T> {
    guarded(operation).map_or(ptr::null_mut(), |value| {
        Box::into_raw(Box::new(Handle(Mutex::new(Some(value)))))
    })
}

unsafe fn name<'a>(value: *const c_char) -> io::Result<&'a str> {
    if value.is_null() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    CStr::from_ptr(value).to_str().map_err(|_| io::ErrorKind::InvalidInput.into())
}

unsafe fn bytes<'a>(data: *const u8, length: usize) -> io::Result<&'a [u8]> {
    if length == 0 {
        return Ok(&[]);
    }
    if data.is_null() || length > isize::MAX as usize {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(slice::from_raw_parts(data, length))
}

macro_rules! handle_functions {
    ($handler:ty, $init:ident, $release:ident, $destroy:ident, $release_fn:expr, $use_release:ident) => {
        #[no_mangle]
        pub unsafe extern "C" fn $init(handle: *mut Handle<$handler>) -> bool {
            use_handle(handle, <$handler>::init)
        }
        #[no_mangle]
        pub unsafe extern "C" fn $release(handle: *mut Handle<$handler>) -> bool {
            $use_release(handle, $release_fn)
        }
        #[no_mangle]
        pub unsafe extern "C" fn $destroy(handle: *mut Handle<$handler>) {
            destroy(handle);
        }
    };
}

handle_functions!(PublishHandler, nngipc_publish_init, nngipc_publish_release, nngipc_publish_destroy,
    |handler| { handler.release(); Ok(()) }, use_handle);
handle_functions!(RequestHandler, nngipc_request_init, nngipc_request_release, nngipc_request_destroy,
    |handler| { handler.release(); Ok(()) }, use_handle);
handle_functions!(ResponseHandler, nngipc_response_init, nngipc_response_release, nngipc_response_destroy,
    ResponseHandler::release, use_lifecycle);
handle_functions!(SubscribeHandler, nngipc_subscribe_init, nngipc_subscribe_release, nngipc_subscribe_destroy,
    SubscribeHandler::release, use_lifecycle);
handle_functions!(AioWorker, nngipc_aio_init, nngipc_aio_release, nngipc_aio_destroy, AioWorker::release, use_lifecycle);

#[no_mangle]
pub unsafe extern "C" fn nngipc_publish_create(endpoint: *const c_char, asynchronous: bool)
    -> *mut Handle<PublishHandler>
{
    create(|| PublishHandler::create(default_ipc_directory(), name(endpoint)?, asynchronous))
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_publish_append(
    handle: *mut Handle<PublishHandler>, data: *const u8, length: usize,
) -> bool {
    use_handle(handle, |handler| handler.append(bytes(data, length)?))
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_publish_send(handle: *mut Handle<PublishHandler>) -> bool {
    use_handle(handle, PublishHandler::send)
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_request_create(endpoint: *const c_char, timeout_ms: i32)
    -> *mut Handle<RequestHandler>
{
    let timeout = (timeout_ms > 0).then(|| Duration::from_millis(timeout_ms as u64));
    create(|| RequestHandler::create(default_ipc_directory(), name(endpoint)?, timeout))
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_request_append(
    handle: *mut Handle<RequestHandler>, data: *const u8, length: usize,
) -> bool {
    use_handle(handle, |handler| handler.append(bytes(data, length)?))
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_request_send(handle: *mut Handle<RequestHandler>) -> bool {
    use_handle(handle, RequestHandler::send)
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_request_recv(
    handle: *mut Handle<RequestHandler>, payload: *mut *mut u8, length: *mut usize,
) -> bool {
    let mut payload = payload.as_mut();
    let mut length = length.as_mut();
    if let Some(value) = payload.as_deref_mut() {
        *value = ptr::null_mut();
    }
    if let Some(value) = length.as_deref_mut() {
        *value = 0;
    }
    use_handle(handle, |handler| {
        if payload.is_none() {
            let size = handler.recv_discard()?;
            if let Some(out) = length {
                *out = size;
            }
            return Ok(());
        }
        let reply = handler.recv()?;
        if !reply.is_empty() {
            if let Some(out) = payload {
                let copy: *mut u8 = libc::malloc(reply.len()).cast();
                if copy.is_null() {
                    return Err(io::ErrorKind::OutOfMemory.into());
                }
                ptr::copy_nonoverlapping(reply.as_ptr(), copy, reply.len());
                *out = copy;
            }
        }
        if let Some(out) = length {
            *out = reply.len();
        }
        Ok(())
    })
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_response_create(
    endpoint: *const c_char, workers: u32, function: Callback, context: *mut c_void,
) -> *mut Handle<ResponseHandler> {
    create(|| ResponseHandler::create(
        default_ipc_directory(), name(endpoint)?, workers as usize, callback(function, context),
    ))
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_response_start(handle: *mut Handle<ResponseHandler>) -> bool {
    use_lifecycle(handle, ResponseHandler::start)
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_response_stop(handle: *mut Handle<ResponseHandler>) -> bool {
    use_lifecycle(handle, ResponseHandler::stop)
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_subscribe_create(
    endpoint: *const c_char, function: Callback, context: *mut c_void,
) -> *mut Handle<SubscribeHandler> {
    create(|| SubscribeHandler::create(default_ipc_directory(), name(endpoint)?, callback(function, context)))
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_subscribe_start(handle: *mut Handle<SubscribeHandler>, asynchronous: bool) -> bool {
    use_lifecycle(handle, |handler| handler.start(asynchronous))
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_subscribe_stop(handle: *mut Handle<SubscribeHandler>) -> bool {
    use_lifecycle(handle, SubscribeHandler::stop)
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_subscribe_filter(
    handle: *mut Handle<SubscribeHandler>, prefix: *const u8, length: usize, subscribe: bool,
) -> bool {
    use_handle(handle, |handler| {
        let prefix = bytes(prefix, length)?;
        if subscribe { handler.subscribe(prefix) } else { handler.unsubscribe(prefix) }
    })
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_aio_create(
    socket: nng_socket, worker_type: i32, function: Callback, context: *mut c_void,
) -> *mut Handle<AioWorker> {
    create(|| {
        let worker_type = match worker_type {
            0 => WorkerType::Response,
            1 => WorkerType::Subscribe,
            _ => return Err(io::ErrorKind::InvalidInput.into()),
        };
        AioWorker::from_raw_socket(socket, worker_type, callback(function, context))
    })
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_aio_start(handle: *mut Handle<AioWorker>) {
    use_handle(handle, AioWorker::start);
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_aio_stop(handle: *mut Handle<AioWorker>) {
    use_lifecycle(handle, AioWorker::stop);
}

#[no_mangle]
pub unsafe extern "C" fn nngipc_aio_filter(
    handle: *mut Handle<AioWorker>, prefix: *const u8, length: usize, subscribe: bool,
) -> bool {
    use_handle(handle, |handler| {
        let prefix = bytes(prefix, length)?;
        if subscribe { handler.subscribe(prefix) } else { handler.unsubscribe(prefix) }
    })
}
