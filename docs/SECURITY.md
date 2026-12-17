# Lucid Security Principles

Lucid embeds Servo to parse, execute and paint untrusted network content. Security is a foundational requirement, not a final polish task.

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

Lucid embeds Servo 0.9.0 for HTTP(S) sites and does not embed Chromium, CEF or WebView2. The old Lucid HTML/CSS/script prototype remains only for internal demo pages.

Servo currently renders in-process through a software rendering context and frame readback. This initial integration does not create a separate renderer process or a verified Windows sandbox. Servo's origin and web security mechanisms are used by the engine, but Lucid's embedder still needs verification of storage partitioning, permission prompts, crash containment, blocked-request behavior and origin-policy handling.

Do not treat the old Lucid tuple-origin/CORS helper prototypes as enforcement boundaries for the Servo renderer. Do not use experimental Lucid builds for sensitive accounts, payments or security-critical browsing until the embedding, sandbox and policy review milestones have passed.

Do not use experimental Lucid builds for sensitive accounts, payments or security-critical browsing.

## Security reporting

Do not publish exploit details before maintainers can assess and coordinate a fix. A private security contact and formal disclosure policy must be configured before a public stable release.
