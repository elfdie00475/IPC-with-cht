use std::{io, path::Path, time::Duration};

use nng::{ffi, Message, Protocol, Socket};

use crate::{
    aio_worker::{AioWorker, OutputCallback, WorkerType},
    ipc_path::ipc_url,
    ipc_socket::{active_socket, close_socket, dial, nng_result, set_timeout},
};

pub type SubscribeCallback = OutputCallback;

pub struct SubscribeHandler {
    url: String,
    socket: Option<Socket>,
    subscriptions: Vec<Vec<u8>>,
    worker: Option<AioWorker>,
    background: bool,
    callback: Option<SubscribeCallback>,
    timeout: Option<Duration>,
    connected: bool,
}

impl SubscribeHandler {
    pub fn create(
        directory: &Path, endpoint: &str, callback: Option<SubscribeCallback>,
    ) -> io::Result<Self> {
        Self::new(directory, endpoint, true, callback, None)
    }

    /// Opens a subscriber whose messages are received explicitly with `recv`.
    pub fn connect(directory: &Path, endpoint: &str, prefix: &[u8], asynchronous: bool,
                   timeout: Option<Duration>) -> io::Result<Self>
    {
        let mut handler = Self::new(directory, endpoint, false, None, timeout)?;
        handler.subscribe(prefix)?;
        handler.start(asynchronous)?;
        Ok(handler)
    }

    fn new(directory: &Path, endpoint: &str, background: bool,
           callback: Option<SubscribeCallback>, timeout: Option<Duration>) -> io::Result<Self>
    {
        let mut handler = Self {
            url: ipc_url(directory, endpoint)?,
            socket: None,
            subscriptions: Vec::new(),
            worker: None,
            background,
            callback,
            timeout,
            connected: false,
        };
        handler.init()?;
        Ok(handler)
    }

    pub fn init(&mut self) -> io::Result<()> {
        if self.socket.is_none() {
            let socket = Socket::new(Protocol::Sub0)?;
            if let Some(timeout) = self.timeout {
                set_timeout(&socket, c"recv-timeout", timeout)?;
            }
            for prefix in &self.subscriptions {
                change_socket_subscription(&socket, prefix, true)?;
            }
            self.socket = Some(socket);
        }
        Ok(())
    }

    pub fn start(&mut self, asynchronous: bool) -> io::Result<()> {
        let socket = active_socket(&self.socket)?;
        if self.worker.is_some() {
            return Ok(());
        }
        let worker = if self.background {
            let mut worker = AioWorker::create(socket, WorkerType::Subscribe, self.callback.clone())?;
            for prefix in &self.subscriptions {
                worker.subscribe(prefix)?;
            }
            worker.start()?;
            Some(worker)
        } else {
            None
        };
        if !self.connected {
            dial(socket, &self.url, asynchronous)?;
            self.connected = true;
        }
        self.worker = worker;
        Ok(())
    }

    pub fn subscribe(&mut self, prefix: &[u8]) -> io::Result<()> {
        self.change_subscription(prefix, true)
    }

    pub fn unsubscribe(&mut self, prefix: &[u8]) -> io::Result<()> {
        self.change_subscription(prefix, false)
    }

    fn change_subscription(&mut self, prefix: &[u8], subscribe: bool) -> io::Result<()> {
        let socket = active_socket(&self.socket)?;
        let existing = self.subscriptions.iter().position(|value| value == prefix);
        if subscribe == existing.is_some() {
            return Ok(());
        }
        change_socket_subscription(socket, prefix, subscribe)?;
        if let Some(worker) = &self.worker {
            let result = if subscribe { worker.subscribe(prefix) } else { worker.unsubscribe(prefix) };
            if let Err(error) = result {
                change_socket_subscription(socket, prefix, !subscribe)?;
                return Err(error);
            }
        }
        if let Some(index) = existing {
            self.subscriptions.swap_remove(index);
        } else {
            self.subscriptions.push(prefix.to_vec());
        }
        Ok(())
    }

    pub fn recv(&self) -> io::Result<Message> {
        if self.background {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "subscriber uses a callback worker"));
        }
        Ok(active_socket(&self.socket)?.recv()?)
    }

    pub fn stop(&mut self) -> io::Result<()> {
        match self.worker.take() {
            Some(mut worker) => worker.stop(),
            None => Ok(()),
        }
    }

    pub fn release(&mut self) -> io::Result<()> {
        let stopped = self.stop();
        close_socket(&mut self.socket);
        self.connected = false;
        stopped
    }
}

impl Drop for SubscribeHandler {
    fn drop(&mut self) {
        let _ = self.release();
    }
}

fn change_socket_subscription(socket: &Socket, prefix: &[u8], subscribe: bool) -> io::Result<()> {
    let operation = if subscribe { ffi::nng_sub0_socket_subscribe } else { ffi::nng_sub0_socket_unsubscribe };
    // SAFETY: The socket is open and the prefix is valid during the call.
    nng_result(unsafe { operation(socket.nng_socket(), prefix.as_ptr().cast(), prefix.len()) } as u32)
}
