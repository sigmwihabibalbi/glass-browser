# Aurel Browser

A lightweight Rust browser shell with an embedded native web view and a liquid-glass inspired auto-hiding toolbar. The address field and back, forward, and reload controls work inside the app. Windows uses WebView2; macOS and Linux use WebKit.

## Run

```sh
cargo run --release
```

Windows requires the Microsoft Edge WebView2 Runtime. Linux requires WebKitGTK 4.1 development libraries.

The ad switch performs basic cosmetic hiding of common ad containers after they appear. It does not intercept or block network requests. A VPN is not included: a working VPN needs a tunnel service/provider and platform-specific networking integration, and this project has neither. The app currently has a single browsing surface and does not provide isolated private storage or Firefox-level protection.
