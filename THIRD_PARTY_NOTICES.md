# Third-party notices

Lucid is an independent browser implementation. It does not bundle or embed Chromium, CEF, Microsoft Edge WebView2, Blink, WebKit or Gecko.

## Desktop UI and graphics

Lucid uses the Rust `eframe` / `egui` ecosystem for its native application interface and page painting. Their upstream repositories and license files are available at https://github.com/emilk/egui.

## Networking and serialization

- `reqwest` is used for HTTP(S) transport with rustls TLS support. See https://github.com/seanmonstar/reqwest.
- `adblock-rust` is used for ABP/uBlock-compatible network filter parsing and matching. See https://github.com/brave/adblock-rust.
- `serde` and `serde_json` are used for profile serialization. See https://github.com/serde-rs/serde.

## Image decoding

The `image` crate is used for supported raster image decoding. See https://github.com/image-rs/image.

## Lucid-owned systems

The browser shell, navigation flow, HTML parser prototype, DOM-related structures, CSS subset, resource discovery, layout/paint pipeline and Lucid Script interpreter prototype are maintained in this repository. These systems are experimental and are not yet standards-complete.

Before public releases, generate and review a complete dependency/license inventory (for example with cargo-about), include required notices, and verify every dependency license and redistribution condition against the final packaging model.
