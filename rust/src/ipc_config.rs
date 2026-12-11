use std::path::Path;

pub fn default_ipc_directory() -> &'static Path {
    Path::new(option_env!("NNGIPC_DIR_PATH").unwrap_or("/tmp/nngipc/"))
}
