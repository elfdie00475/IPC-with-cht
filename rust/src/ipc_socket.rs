use std::{ffi::CStr, io, num::NonZeroU32, time::Duration};

use nng::{ffi, Message, Socket};

pub(crate) fn nng_result(code: u32) -> io::Result<()> {
    match NonZeroU32::new(code) {
        Some(error) => Err(nng::Error::from(error).into()),
        None => Ok(()),
    }
}

pub(crate) fn dial(socket: &Socket, url: &str, asynchronous: bool) -> io::Result<()> {
    if asynchronous {
        Ok(socket.dial_async(url)?)
    } else {
        Ok(socket.dial(url)?)
    }
}

pub(crate) fn active_socket(socket: &Option<Socket>) -> io::Result<&Socket> {
    socket.as_ref().ok_or_else(|| io::ErrorKind::NotConnected.into())
}

pub(crate) fn close_socket(socket: &mut Option<Socket>) {
    if let Some(socket) = socket.take() {
        socket.close();
    }
}

pub(crate) fn set_timeout(socket: &Socket, option: &CStr, timeout: Duration) -> io::Result<()> {
    let millis = timeout.as_millis().max(u128::from(!timeout.is_zero()));
    let millis = i32::try_from(millis)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NNG timeout exceeds i32 milliseconds"))?;
    // SAFETY: The socket remains open and the option name is NUL-terminated.
    nng_result(unsafe { ffi::nng_socket_set_ms(socket.nng_socket(), option.as_ptr(), millis) } as u32)
}

pub(crate) fn set_io_timeouts(socket: &Socket, timeout: Duration) -> io::Result<()> {
    set_timeout(socket, c"send-timeout", timeout)?;
    set_timeout(socket, c"recv-timeout", timeout)
}

pub(crate) fn append(pending: &mut Option<Message>, bytes: &[u8]) -> io::Result<()> {
    if bytes.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "empty message fragment"));
    }
    let message = pending.get_or_insert_with(Message::new);
    // SAFETY: The message and slice are valid for the duration of this copy.
    let result = nng_result(unsafe {
        ffi::nng_msg_append(message.nng_msg(), bytes.as_ptr().cast(), bytes.len())
    } as u32);
    if result.is_err() {
        *pending = None;
    }
    result
}

pub(crate) fn send_pending(socket: &Socket, pending: &mut Option<Message>) -> io::Result<()> {
    let message = pending.take()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no pending message"))?;
    send_message(socket, message)
}

pub(crate) fn send_message(socket: &Socket, message: impl Into<Message>) -> io::Result<()> {
    socket.send(message).map_err(|(_, error)| error.into())
}
