use std::{io, path::Path};

use nng::{Message, Protocol, Socket};

use crate::{
    ipc_path::ipc_url,
    ipc_socket::{active_socket, append, close_socket, dial, send_message, send_pending},
};

pub struct PublishHandler {
    url: String,
    socket: Option<Socket>,
    pending: Option<Message>,
}

impl PublishHandler {
    pub fn create(directory: &Path, endpoint: &str, asynchronous: bool) -> io::Result<Self> {
        let mut handler = Self {
            url: ipc_url(directory, endpoint)?,
            socket: None,
            pending: None,
        };
        handler.open(asynchronous)?;
        Ok(handler)
    }

    pub fn init(&mut self) -> io::Result<()> {
        self.open(false)
    }

    fn open(&mut self, asynchronous: bool) -> io::Result<()> {
        if self.socket.is_none() {
            let socket = Socket::new(Protocol::Pub0)?;
            dial(&socket, &self.url, asynchronous)?;
            self.socket = Some(socket);
        }
        Ok(())
    }

    pub fn append(&mut self, bytes: &[u8]) -> io::Result<()> {
        active_socket(&self.socket)?;
        append(&mut self.pending, bytes)
    }

    pub fn send(&mut self) -> io::Result<()> {
        send_pending(active_socket(&self.socket)?, &mut self.pending)
    }

    pub fn send_message(&self, message: impl Into<Message>) -> io::Result<()> {
        send_message(active_socket(&self.socket)?, message)
    }

    pub fn release(&mut self) {
        self.pending = None;
        close_socket(&mut self.socket);
    }
}

impl Drop for PublishHandler {
    fn drop(&mut self) {
        self.release();
    }
}
