# Aurel Browser

A lightweight Rust browser shell with an embedded native web view. Its auto-hiding toolbar uses a clear, iridescent, liquid-glass inspired treatment and integrates draggable window controls. Windows uses WebView2; macOS and Linux use WebKit.

## Run

```sh
cargo run --release
```

Windows requires the Microsoft Edge WebView2 Runtime. Linux requires WebKitGTK 4.1 development libraries.

The toolbar’s liquid-glass look is implemented in the web view with CSS highlights, color separation, and a clear lens surface. It is not rendered by the rust-glass GPU framework: rust-glass owns a wgpu window renderer and cannot directly paint over Wry’s native web view in this architecture. The toolbar controls and auto-hide behavior work in-app.
