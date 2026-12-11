use std::{io, path::Path, sync::mpsc, time::Duration};

use nng::{Message, PipeEvent, Protocol, Socket};

use crate::{
    ipc_path::ipc_url,
    ipc_socket::{active_socket, append, close_socket, send_message, send_pending, set_io_timeouts},
};

pub struct RequestHandler {
    url: String,
    timeout: Option<Duration>,
    socket: Option<Socket>,
    pending: Option<Message>,
}

impl RequestHandler {
    /// A positive timeout applies to the first connection and to each send and receive.
    pub fn create(directory: &Path, endpoint: &str, timeout: Option<Duration>) -> io::Result<Self> {
        let mut handler = Self {
            url: ipc_url(directory, endpoint)?,
            timeout: timeout.filter(|value| !value.is_zero()),
            socket: None,
            pending: None,
        };
        handler.init()?;
        Ok(handler)
    }

    pub fn init(&mut self) -> io::Result<()> {
        if self.socket.is_some() {
            return Ok(());
        }
        let socket = Socket::new(Protocol::Req0)?;
        if let Some(timeout) = self.timeout {
            set_io_timeouts(&socket, timeout)?;
            let (connected, ready) = mpsc::sync_channel(1);
            socket.pipe_notify(move |_, event| {
                if event == PipeEvent::AddPost {
                    let _ = connected.try_send(());
                }
            })?;
            socket.dial_async(&self.url)?;
            ready.recv_timeout(timeout).map_err(|_| {
                io::Error::new(io::ErrorKind::TimedOut, "NNG request connection timed out")
            })?;
        } else {
            socket.dial(&self.url)?;
        }
        self.socket = Some(socket);
        Ok(())
    }

    pub fn append(&mut self, bytes: &[u8]) -> io::Result<()> {
        active_socket(&self.socket)?;
        append(&mut self.pending, bytes)
    }

    pub fn send(&mut self) -> io::Result<()> {
        send_pending(active_socket(&self.socket)?, &mut self.pending)
    }

    pub fn recv(&mut self) -> io::Result<Message> {
        Ok(active_socket(&self.socket)?.recv()?)
    }

    /// Consumes the reply and returns its size without allocating a payload copy.
    pub fn recv_discard(&mut self) -> io::Result<usize> {
        Ok(self.recv()?.len())
    }

    pub fn request(&mut self, message: impl Into<Message>) -> io::Result<Message> {
        send_message(active_socket(&self.socket)?, message)?;
        self.recv()
    }

    pub fn release(&mut self) {
        self.pending = None;
        close_socket(&mut self.socket);
    }
}

impl Drop for RequestHandler {
    fn drop(&mut self) {
        self.release();
    }
}
