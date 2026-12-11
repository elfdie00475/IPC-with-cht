use std::{
    io,
    ptr::{self, NonNull},
    sync::{mpsc, Arc},
    thread::{self, JoinHandle},
    time::Duration,
};

use nng::{ffi, Socket};

use crate::ipc_socket::nng_result;

/// A callback can return reply bytes or consume the message without replying.
pub type OutputCallback = Arc<dyn Fn(&[u8]) -> Option<Vec<u8>> + Send + Sync>;

#[derive(Clone, Copy)]
pub enum WorkerType {
    Response,
    Subscribe,
}

pub struct AioWorker {
    socket: ffi::nng_socket,
    socket_owner: Option<Socket>,
    worker_type: WorkerType,
    callback: Option<OutputCallback>,
    context: Option<ffi::nng_ctx>,
    running: Option<Running>,
}

struct Running {
    stop: mpsc::SyncSender<()>,
    join: JoinHandle<()>,
}

impl AioWorker {
    pub fn create(socket: &Socket, worker_type: WorkerType, callback: Option<OutputCallback>)
        -> io::Result<Self>
    {
        // SAFETY: The cloned socket keeps this handle valid.
        let mut worker = unsafe { Self::from_raw_socket(socket.nng_socket(), worker_type, callback)? };
        worker.socket_owner = Some(socket.clone());
        Ok(worker)
    }

    /// # Safety
    /// The caller must keep the NNG socket open in this library until the worker is released.
    pub unsafe fn from_raw_socket(
        socket: ffi::nng_socket,
        worker_type: WorkerType,
        callback: Option<OutputCallback>,
    ) -> io::Result<Self> {
        let mut worker = Self {
            socket,
            socket_owner: None,
            worker_type,
            callback,
            context: None,
            running: None,
        };
        worker.init()?;
        Ok(worker)
    }

    pub fn init(&mut self) -> io::Result<()> {
        if self.context.is_none() {
            let mut context = ffi::nng_ctx::NNG_CTX_INITIALIZER;
            // SAFETY: The socket remains open while the context is owned by this worker.
            nng_result(unsafe { ffi::nng_ctx_open(&mut context, self.socket) } as u32)?;
            self.context = Some(context);
        }
        Ok(())
    }

    pub fn start(&mut self) -> io::Result<()> {
        if self.running.is_some() {
            return Ok(());
        }
        let context = self.context.ok_or(io::ErrorKind::NotConnected)?;
        let (stop, stopped) = mpsc::sync_channel(1);
        let callback = self.callback.clone();
        let worker_type = self.worker_type;
        let join = thread::Builder::new().name("nngipc-aio".into()).spawn(move || {
            run(context, worker_type, callback, stopped);
        })?;
        self.running = Some(Running { stop, join });
        Ok(())
    }

    pub fn stop(&mut self) -> io::Result<()> {
        let Some(running) = self.running.take() else {
            return Ok(());
        };
        let _ = running.stop.try_send(());
        let closed = self.close_context();
        let joined = running.join.join().map_err(|_| io::Error::other("IPC callback panicked"));
        closed.and(joined)
    }

    pub fn release(&mut self) -> io::Result<()> {
        self.stop().and(self.close_context())
    }

    fn close_context(&mut self) -> io::Result<()> {
        if let Some(context) = self.context.take() {
            // SAFETY: Closing the context cancels its pending NNG operations.
            nng_result(unsafe { ffi::nng_ctx_close(context) } as u32)?;
        }
        Ok(())
    }

    pub fn subscribe(&self, prefix: &[u8]) -> io::Result<()> {
        self.change_subscription(prefix, true)
    }

    pub fn unsubscribe(&self, prefix: &[u8]) -> io::Result<()> {
        self.change_subscription(prefix, false)
    }

    fn change_subscription(&self, prefix: &[u8], subscribe: bool) -> io::Result<()> {
        let context = self.context.ok_or(io::ErrorKind::NotConnected)?;
        let operation = if subscribe {
            ffi::nng_sub0_ctx_subscribe
        } else {
            ffi::nng_sub0_ctx_unsubscribe
        };
        // SAFETY: NNG reads the prefix only during the call.
        nng_result(unsafe { operation(context, prefix.as_ptr().cast(), prefix.len()) } as u32)
    }
}

impl Drop for AioWorker {
    fn drop(&mut self) {
        let _ = self.release();
    }
}

struct Incoming(NonNull<ffi::nng_msg>);

impl Incoming {
    fn receive(context: ffi::nng_ctx) -> io::Result<Self> {
        let mut msg = ptr::null_mut();
        // SAFETY: NNG supplies the message through the valid out pointer.
        nng_result(unsafe { ffi::nng_ctx_recvmsg(context, &mut msg, 0) } as u32)?;
        NonNull::new(msg).map(Self).ok_or_else(|| io::Error::other("missing IPC message"))
    }

    fn as_bytes(&self) -> &[u8] {
        // SAFETY: This worker owns the message for the lifetime of the slice.
        unsafe {
            let len = ffi::nng_msg_len(self.0.as_ptr());
            if len == 0 {
                &[]
            } else {
                std::slice::from_raw_parts(ffi::nng_msg_body(self.0.as_ptr()).cast(), len)
            }
        }
    }

    fn reply(self, context: ffi::nng_ctx, bytes: &[u8]) -> io::Result<()> {
        // SAFETY: The request message is uniquely owned. A successful send takes ownership.
        unsafe {
            ffi::nng_msg_clear(self.0.as_ptr());
            nng_result(ffi::nng_msg_append(self.0.as_ptr(), bytes.as_ptr().cast(), bytes.len()) as u32)?;
            nng_result(ffi::nng_ctx_sendmsg(context, self.0.as_ptr(), 0) as u32)?;
        }
        std::mem::forget(self);
        Ok(())
    }
}

impl Drop for Incoming {
    fn drop(&mut self) {
        // SAFETY: An unsent message still belongs to the worker.
        unsafe { ffi::nng_msg_free(self.0.as_ptr()) };
    }
}

fn run(
    context: ffi::nng_ctx,
    worker_type: WorkerType,
    callback: Option<OutputCallback>,
    stopped: mpsc::Receiver<()>,
) {
    loop {
        if !matches!(stopped.try_recv(), Err(mpsc::TryRecvError::Empty)) {
            break;
        }
        let result = Incoming::receive(context).and_then(|message| {
            if !matches!(stopped.try_recv(), Err(mpsc::TryRecvError::Empty)) {
                return Err(nng::Error::Closed.into());
            }
            let reply = callback.as_ref().and_then(|callback| callback(message.as_bytes()));
            if !matches!(stopped.try_recv(), Err(mpsc::TryRecvError::Empty)) {
                return Err(nng::Error::Closed.into());
            }
            if let (WorkerType::Response, Some(bytes)) = (worker_type, reply) {
                if !bytes.is_empty() {
                    message.reply(context, &bytes)?;
                }
            }
            Ok(())
        });
        if let Err(error) = result {
            if matches!(error.get_ref().and_then(|value| value.downcast_ref::<nng::Error>()),
                Some(nng::Error::Closed | nng::Error::Canceled))
            {
                break;
            }
            eprintln!("nngipc worker: {error}");
            if !matches!(stopped.recv_timeout(Duration::from_secs(1)), Err(mpsc::RecvTimeoutError::Timeout)) {
                break;
            }
        }
    }
}
