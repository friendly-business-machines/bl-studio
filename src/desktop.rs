//! Desktop entry point. Job workers must run before any window or runtime starts.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
fn main() {
    match std::env::args_os().nth(1).as_deref() {
        Some(arg) if arg == "--version" => println!("bl-studio {}", env!("CARGO_PKG_VERSION")),
        Some(arg) if arg == "--bl-worker" => {
            if let Err(error) = bl_studio_server::worker(std::path::Path::new(".")) {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        _ => bl_studio::start_desktop(),
    }
}
