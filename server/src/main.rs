fn main() {
    let arg = std::env::args_os().nth(1);
    if arg.as_deref() == Some("--version".as_ref()) {
        println!("bl-studio-server {}", env!("CARGO_PKG_VERSION"));
    } else if arg.as_deref() == Some("--bl-worker".as_ref()) {
        if let Err(e) = bl_studio_server::worker(std::path::Path::new(".")) {
            eprintln!("{e}");
            std::process::exit(1);
        }
    } else {
        bl_studio_server::serve()
    }
}
