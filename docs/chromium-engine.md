# Chromium / CEF Integration Notes

## What changed

Ordinary HTTP(S) pages now render in a CEF-backed `egui_webview::WebView`. Lucid keeps its own navigation chrome, tab model, workspaces, themes and local profile services. The prototype `lucid-engine` renderer remains available only for the local `lucid://demo` page.

CEF is initialized at the very beginning of `main`. Its webview registry is created from eframe's creation context and serviced from `output_hook`. A stable webview ID is derived from each Lucid tab ID. Hidden tabs are kept alive while other tabs or Lucid browser panels are visible.

## First run

The package enables the CEF download UI. The first time a page is opened, Lucid may need to download and install the CEF runtime into the per-user cache. The persistent web profile is stored under:

```text
%APPDATA%\Lucid\ChromiumProfile
```

That directory contains web data including cookies, localStorage and HTTP cache. Do not copy or share it as a generic log bundle.

## Security warning

The currently documented `egui_webview` CEF integration does not support the Chromium sandbox on Windows. Lucid explicitly sets `sandbox: false` so the browser can run, but this removes a critical process boundary. A renderer compromise may execute with the Lucid user's account permissions.

This is an experimental engineering build, not a safe daily-driver browser. Do not use it for banking, payments, password vaults or sensitive accounts until a supported Windows sandbox has been integrated and tested. Do not expose filesystem/process/native operations to page JavaScript.

## Current limitations

The existing adblock-rust service is not yet attached to CEF's resource-request interception hooks. Lucid checks its existing navigation blocklist and filter rules before address-bar navigations, but it does not yet filter all scripts, images, frames and other subresources requested by Chromium. Do not treat the legacy filter-list UI as a complete blocker on Chromium pages.\n\nThe integration provides the Chromium web platform for ordinary website content, but it does not yet provide the complete Chrome browser product. The following still require Lucid work:

- Extension installation, permissions and Chrome extension API compatibility.
- Browser-integrated download events and download protection.
- PDF viewing and print/preview dialogs.
- Password manager, passkeys and autofill.
- Built-in translation and cross-device sync.
- Site permission and certificate-warning UX.
- Browser task manager, per-site process controls and accessibility validation.
- Production update verification and rollback.

The CEF webview is embedded using off-screen rendering. This can introduce additional texture-copy/compositing work compared with Chrome's native window compositor; performance needs to be measured rather than assumed.

## Verification checklist

- [ ] Windows release build succeeds with CEF features enabled.
- [ ] First-run CEF install works on a clean Windows machine.
- [ ] CEF profile persists cookies and localStorage after restart.
- [ ] Google, YouTube, Reddit, Discord, GitHub and Wikipedia render and navigate.
- [ ] Script-heavy login flows work without exposing privileged IPC.
- [ ] Back, forward, reload, redirects, fragment navigation and client-side routing are correct.
- [ ] Background tabs retain state and are released after tab close.
- [ ] User-initiated new windows open in a new Lucid tab; pop-ups without a user gesture are blocked.
- [ ] Downloads, media playback, PDF responses and file dialogs have defined behavior.
- [ ] Performance is benchmarked against Chrome under identical conditions.
- [ ] Windows sandbox and process isolation are verified before any general release.
