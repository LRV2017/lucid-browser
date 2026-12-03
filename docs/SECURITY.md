# Lucid Security Principles

Lucid parses and paints untrusted network content directly. Security is a foundational requirement, not a final polish task.

## Required protections before general browsing

- Strict URL parsing, scheme allow-listing and safe redirect handling.
- TLS certificate verification and safe certificate-error behavior.
- Same-Origin Policy, CORS, CSP, CORP/COOP/COEP, mixed-content and secure-context enforcement.
- Origin-keyed and partitioned cookies/storage with quota enforcement.
- Sandboxed renderer with least privilege, site isolation and process separation.
- Authenticated, validated IPC messages between browser and renderer.
- Per-origin permission prompts and revocation for camera, microphone, location, notifications, clipboard and device APIs.
- Safe download handling, file-type inspection and executable warnings.
- Memory-safe parsers, bounded script execution and bounded resource consumption.
- Fuzzing, dependency auditing, crash containment and a security response process.

## Current prototype limitations

Lucid does not embed Chromium, CEF, WebView2 or another browser engine. It uses its own early HTML/CSS/resource/layout/paint code and a separate limited Lucid Script interpreter. The native browser shell currently fetches HTTP(S) documents and selected resources through Rust networking/TLS libraries.

Lucid has early tuple-origin, CORS response-header and mixed-content helper primitives, but they are not yet a complete or universally enforced origin security model. DOM event targets are linked to the mutable DOM tree, but script-controlled handlers are not exposed.

The page renderer and restricted script interpreter currently run in the browser application process. The interpreter has execution limits and no filesystem, process or network host APIs, but this is not a renderer sandbox. Lucid does not yet have production-grade site isolation, a complete origin model, cookies/storage security model, a complete DOM event model, mature permission manager or independent security audit.

Do not use experimental Lucid builds for sensitive accounts, payments or security-critical browsing.

## Security reporting

Do not publish exploit details before maintainers can assess and coordinate a fix. A private security contact and formal disclosure policy must be configured before a public stable release.
