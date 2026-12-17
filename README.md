# Aurel Browser

A lightweight Rust browser app with a native in-app web view and liquid-glass inspired browser chrome. It uses the platform web engine: WebView2 on Windows and WebKit on macOS/Linux. Pages render inside the Aurel window; it does not launch your default browser.

## Run

```sh
cargo run --release
```

Windows requires the Microsoft Edge WebView2 Runtime. Linux requires WebKitGTK 4.1 development libraries. The current prototype has one browsing surface with in-page address, back, forward, and reload controls. It is not Firefox and does not yet implement full tabs, private storage isolation, or tracking protection.
