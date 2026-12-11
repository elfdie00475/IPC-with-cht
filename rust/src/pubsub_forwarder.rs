use std::{ffi::{CStr, CString}, io, path::Path, ptr};

use nng::ffi;

use crate::{ipc_path::ipc_url, ipc_socket::nng_result};

struct Runtime;

impl Drop for Runtime {
    fn drop(&mut self) {
        // SAFETY: The raw sockets are closed before this NNG reference is released.
        unsafe { ffi::nng_fini() };
    }
}

struct RawSocket(ffi::nng_socket);

impl RawSocket {
    fn open(open: unsafe extern "C" fn(*mut ffi::nng_socket) -> i32) -> io::Result<Self> {
        let mut socket = ffi::nng_socket::NNG_SOCKET_INITIALIZER;
        // SAFETY: NNG is initialized and the handle storage is writable.
        nng_result(unsafe { open(&mut socket) } as u32)?;
        Ok(Self(socket))
    }

    fn listen(&self, url: &str, buffer_option: &CStr) -> io::Result<()> {
        let url = CString::new(url)?;
        let mut listener = ffi::nng_listener::NNG_LISTENER_INITIALIZER;
        // SAFETY: The socket is open and owns the listener until the socket is closed.
        unsafe {
            nng_result(ffi::nng_socket_set_int(self.0, buffer_option.as_ptr(), 256) as u32)?;
            nng_result(ffi::nng_listener_create(&mut listener, self.0, url.as_ptr()) as u32)?;
            if let Err(error) =
                nng_result(ffi::nng_listener_set_int(listener, c"ipc:permissions".as_ptr(), 0o755) as u32)
            {
                eprintln!("nngipc forwarder: cannot set IPC permissions: {error}");
            }
            nng_result(ffi::nng_listener_start(listener, 0) as u32)
        }
    }
}

impl Drop for RawSocket {
    fn drop(&mut self) {
        // SAFETY: The socket and both listener lifetimes are owned by the forwarder.
        unsafe { ffi::nng_socket_close(self.0) };
    }
}

/// Blocks while forwarding raw messages from the SUB listener to the PUB listener.
pub fn run_pubsub_forwarder(directory: &Path, frontend: &str, backend: &str) -> io::Result<()> {
    if frontend == backend {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "front and back must differ"));
    }
    let front_url = ipc_url(directory, frontend)?;
    let back_url = ipc_url(directory, backend)?;
    // SAFETY: NULL uses default initialization and obtains one NNG reference.
    nng_result(unsafe { ffi::nng_init(ptr::null()) }.0)?;
    let _runtime = Runtime;
    let front = RawSocket::open(ffi::nng_sub0_open_raw)?;
    let back = RawSocket::open(ffi::nng_pub0_open_raw)?;
    front.listen(&front_url, c"recv-buffer")?;
    back.listen(&back_url, c"send-buffer")?;
    println!("Pub/Sub forwarder listening on {front_url} and {back_url}");
    // SAFETY: Both open sockets remain alive for this blocking call.
    nng_result(unsafe { ffi::nng_device(front.0, back.0) }.0)
}
