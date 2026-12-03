fn main() {
    if let Err(error) = lucid_browser::app::run_lucid() {
        eprintln!("Lucid exited with an error: {error}");
        std::process::exit(1);
    }
}
