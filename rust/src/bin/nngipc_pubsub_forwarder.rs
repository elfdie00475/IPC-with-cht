use std::{env, path::PathBuf, process::ExitCode};

use nngipc::{default_ipc_directory, run_pubsub_forwarder};

fn main() -> ExitCode {
    let names: Vec<_> = env::args_os().skip(1).take(3).collect();
    if let [front, back] = names.as_slice() {
        if let (Some(front), Some(back)) = (front.to_str(), back.to_str()) {
            let path = env::var_os("NNGIPC_DIR_PATH").map(PathBuf::from)
                .unwrap_or_else(|| default_ipc_directory().to_path_buf());
            return match run_pubsub_forwarder(&path, front, back) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("nngipc_pubsub_forwarder: {error}");
                    ExitCode::FAILURE
                }
            };
        }
    }
    eprintln!("Usage: nngipc_pubsub_forwarder <frontend_ipc_name> <backend_ipc_name>");
    ExitCode::FAILURE
}
