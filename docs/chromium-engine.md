# Chromium / CEF Integration Notes

## What changed

Ordinary HTTP(S) pages are routed through a CEF-backed `egui_webview::WebView`. Lucid retains its own navigation chrome, tab model, workspaces, themes and local profile services. The custom Lucid Engine remains for the local `lucid://demo` page only.

CEF is initialized at the beginning of `main`. The webview registry is created from eframe's creation context and serviced from `output_hook`. Stable webview IDs are derived from Lucid tab IDs. Hidden tabs are kept alive while other tabs or Lucid panels are visible.

## Build-time dependency

The published `egui_webview` crate exposes its CEF backend through the `cef` feature. The CEF dependency downloads roughly 1 GB of CEF binaries the first time it is built. Windows additionally needs CMake and Ninja for its C++ wrapper. Set `CEF_PATH` to share a cached CEF download across builds.

CEF is not downloaded by Lucid on first launch. The final Windows distribution must include the CEF runtime DLLs and resources (including locale files) matching the build. Copying only `lucid-browser.exe` does not create a runnable portable browser.

## Security warning

The current integration documents that Chromium's sandbox is not supported on Windows. Lucid explicitly sets `sandbox: false`, removing a critical process boundary: a renderer exploit may run with the Lucid user's account permissions.

This is an experimental engineering build, not a safe daily-driver browser. Do not use it for banking, payments, password vaults or sensitive accounts until a supported Windows sandbox has been integrated and tested. Do not expose filesystem/process/native operations to page JavaScript.

## Performance limitation

This backend uses CEF off-screen rendering. Pages are painted on the CPU and uploaded as textures for egui; this is not Chrome's native GPU compositor. It may be slower than Chrome for animation, video, high-DPI windows and complex content. No Chrome-vs-Lucid benchmark has been completed. A native accelerated CEF window/compositor may be necessary to meet the original speed target.

## Current limitations

- Extension installation, permissions and Chrome extension API compatibility.
- Browser-integrated CEF download events and download protection.
- PDF viewing and print/preview dialogs.
- Password manager, passkeys and autofill.
- Built-in translation and cross-device sync.
- Site permission and certificate-warning UX.
- Browser task manager and accessibility validation.
- CEF subresource-request filtering: the current adblock service is not attached to CEF's resource interception hooks.
- JavaScript dialogs, native file pickers and drag-and-drop (unsupported by the current embedder).
- Production update verification and rollback.

## Verification checklist

- [ ] Windows release build succeeds against the published CEF integration.
- [ ] First CEF build succeeds with the required native toolchain.
- [ ] Full matching CEF runtime is included in the Windows ZIP.
- [ ] CEF profile persists cookies and localStorage after restart.
- [ ] Google, YouTube, Reddit, Discord, GitHub and Wikipedia render and navigate.
- [ ] Script-heavy login flows work without privileged IPC.
- [ ] Back, forward, reload, redirects, fragment navigation and client-side routing work.
- [ ] Background tabs retain state and are released after tab close.
- [ ] User-initiated new windows open in a new Lucid tab; unsolicited pop-ups remain blocked.
- [ ] Downloads, media playback, PDF responses and file dialogs have defined behavior.
- [ ] Performance is benchmarked against Chrome under identical conditions.
- [ ] Windows sandbox and process isolation are verified before general release.
