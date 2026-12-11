use std::{
    ffi::OsStr,
    fs::{File, OpenOptions},
    io::{self, Write},
    os::fd::AsRawFd,
    os::unix::fs::OpenOptionsExt,
    path::Path,
    process::Command,
    sync::mpsc,
    thread::{self, JoinHandle},
    time::Duration,
};

pub fn run_cmd(program: impl AsRef<OsStr>, args: &[&OsStr]) -> io::Result<bool> {
    Ok(Command::new(program).args(args).status()?.success())
}

/// Copies into a C byte buffer and returns whether the complete string fit.
pub fn copy_string(destination: &mut [u8], source: &str) -> bool {
    if destination.is_empty() {
        return false;
    }
    let source = source.split('\0').next().unwrap_or_default().as_bytes();
    let length = source.len().min(destination.len() - 1);
    destination[..length].copy_from_slice(&source[..length]);
    destination[length..].fill(0);
    length == source.len()
}

/// A cancellable one-shot timer.
#[derive(Default)]
pub struct Timer {
    running: Option<(mpsc::SyncSender<()>, JoinHandle<()>)>,
}

impl Timer {
    pub fn start(&mut self, delay: Duration, callback: impl FnOnce() + Send + 'static)
        -> io::Result<()>
    {
        self.stop()?;
        let (cancel, canceled) = mpsc::sync_channel(1);
        let worker = thread::Builder::new().name("nngipc-timer".into()).spawn(move || {
            if matches!(canceled.recv_timeout(delay), Err(mpsc::RecvTimeoutError::Timeout)) {
                callback();
            }
        })?;
        self.running = Some((cancel, worker));
        Ok(())
    }

    pub fn stop(&mut self) -> io::Result<()> {
        if let Some((cancel, worker)) = self.running.take() {
            let _ = cancel.try_send(());
            worker.join().map_err(|_| io::Error::other("timer callback panicked"))?;
        }
        Ok(())
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

/// Holds the process lock for as long as this value is alive.
pub struct SingleInstance {
    _file: File,
}

impl SingleInstance {
    pub fn acquire(path: &Path) -> io::Result<Option<Self>> {
        let mut file = OpenOptions::new().read(true).write(true).create(true)
            .truncate(false).mode(0o644).open(path)?;
        // SAFETY: The file descriptor remains valid for the life of the lock.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            let error = io::Error::last_os_error();
            return if error.kind() == io::ErrorKind::WouldBlock { Ok(None) } else { Err(error) };
        }
        file.set_len(0)?;
        writeln!(file, "{}", std::process::id())?;
        Ok(Some(Self { _file: file }))
    }
}
