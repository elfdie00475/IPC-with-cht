use std::{io, path::Path};

pub(crate) fn ipc_url(directory: &Path, endpoint: &str) -> io::Result<String> {
    if endpoint.is_empty() || endpoint == "." || endpoint == ".." || endpoint.contains(['/', '\0']) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "IPC endpoint must be a basename"));
    }
    let path = directory.join(endpoint);
    let path = path.to_str().filter(|path| !path.contains('\0'));
    if directory.as_os_str().is_empty() || path.is_none() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid IPC directory"));
    }
    std::fs::create_dir_all(directory)?;
    Ok(format!("ipc://{}", path.unwrap()))
}
