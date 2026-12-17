# crunchbrows

A Rust browser prototype with an embedded native web view, custom borderless window controls, a configurable outline tint, SF Pro system font preference, cookies enabled by the platform web view, and a cosmetic ad element hider.

## Run

```sh
cargo run --release
```

Windows needs Microsoft Edge WebView2 Runtime. Linux needs WebKitGTK 4.1 development libraries.

The toolbar currently uses CSS in the web view. rust-glass renders its own wgpu window surface, which cannot directly draw over the Wry child web view in this app's current structure; the toolbar is not yet using the rust-glass renderer. The ad blocker only hides common ad containers after load; it does not filter network requests.
