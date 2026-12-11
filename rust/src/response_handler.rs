use std::{io, path::Path, time::Duration};

use nng::{Message, Protocol, Socket};

use crate::{
    aio_worker::{AioWorker, OutputCallback, WorkerType},
    ipc_path::ipc_url,
    ipc_socket::{active_socket, close_socket, send_message, set_io_timeouts},
};

pub struct ResponseHandler {
    url: String,
    socket: Option<Socket>,
    workers: Vec<AioWorker>,
    worker_count: usize,
    callback: Option<OutputCallback>,
    timeout: Option<Duration>,
    listening: bool,
}

impl ResponseHandler {
    pub fn create(
        directory: &Path, endpoint: &str, worker_count: usize, callback: Option<OutputCallback>,
    ) -> io::Result<Self> {
        Self::new(directory, endpoint, worker_count.clamp(1, 8), callback, None)
    }

    /// Opens an endpoint for manual receive and reply.
    pub fn listen(directory: &Path, endpoint: &str, timeout: Option<Duration>) -> io::Result<Self> {
        let mut handler = Self::new(directory, endpoint, 0, None, timeout)?;
        handler.start()?;
        Ok(handler)
    }

    fn new(directory: &Path, endpoint: &str, worker_count: usize, callback: Option<OutputCallback>,
           timeout: Option<Duration>) -> io::Result<Self>
    {
        let mut handler = Self {
            url: ipc_url(directory, endpoint)?,
            socket: None,
            workers: Vec::new(),
            worker_count,
            callback,
            timeout,
            listening: false,
        };
        handler.init()?;
        Ok(handler)
    }

    pub fn init(&mut self) -> io::Result<()> {
        if self.socket.is_none() {
            let socket = Socket::new(Protocol::Rep0)?;
            if let Some(timeout) = self.timeout {
                set_io_timeouts(&socket, timeout)?;
            }
            self.socket = Some(socket);
        }
        Ok(())
    }

    pub fn start(&mut self) -> io::Result<()> {
        let socket = active_socket(&self.socket)?;
        if !self.workers.is_empty() {
            return Ok(());
        }
        let mut workers = Vec::with_capacity(self.worker_count);
        let mut last_error = None;
        for _ in 0..self.worker_count {
            let result = AioWorker::create(socket, WorkerType::Response, self.callback.clone())
                .and_then(|mut worker| {
                    worker.start()?;
                    Ok(worker)
                });
            match result {
                Ok(worker) => workers.push(worker),
                Err(error) => last_error = Some(error),
            }
        }
        if workers.is_empty() {
            if let Some(error) = last_error {
                return Err(error);
            }
        }
        if !self.listening {
            socket.listen(&self.url)?;
            self.listening = true;
        }
        self.workers = workers;
        Ok(())
    }

    pub fn recv(&mut self) -> io::Result<Message> {
        self.check_manual()?;
        Ok(active_socket(&self.socket)?.recv()?)
    }

    pub fn reply(&mut self, message: impl Into<Message>) -> io::Result<()> {
        self.check_manual()?;
        send_message(active_socket(&self.socket)?, message)
    }

    fn check_manual(&self) -> io::Result<()> {
        if !self.workers.is_empty() {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "response workers are active"));
        }
        if !self.listening {
            return Err(io::ErrorKind::NotConnected.into());
        }
        Ok(())
    }

    pub fn stop(&mut self) -> io::Result<()> {
        let mut result = Ok(());
        for mut worker in self.workers.drain(..) {
            result = result.and(worker.stop());
        }
        result
    }

    pub fn release(&mut self) -> io::Result<()> {
        let stopped = self.stop();
        close_socket(&mut self.socket);
        self.listening = false;
        stopped
    }
}

impl Drop for ResponseHandler {
    fn drop(&mut self) {
        let _ = self.release();
    }
}
