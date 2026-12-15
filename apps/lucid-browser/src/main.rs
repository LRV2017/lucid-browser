use std::path::PathBuf;

fn main() {
    // CEF runs child renderer/GPU processes through this executable. Runtime must
    // be initialized before the application starts so helper invocations are
    // handed to CEF rather than opening a second browser window.
    let profile_root = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir())
        .join("Lucid");
    let cef_options = egui_webview::CefInitOptions {
        // Persist cookies, localStorage and the Chromium HTTP cache between runs.
        cache_dir: Some(profile_root.join("ChromiumProfile")),
        // egui_webview currently documents that CEF's Windows sandbox is not
        // supported. Keep this false explicitly and surface the limitation in
        // product documentation; this build is not for sensitive browsing.
        sandbox: false,
        ..Default::default()
    };
    let _cef_runtime = egui_webview::Runtime::with_cef_options(cef_options);

    if let Err(error) = lucid_browser::app::run_lucid() {
        eprintln!("Lucid exited with an error: {error}");
        std::process::exit(1);
    }
}
