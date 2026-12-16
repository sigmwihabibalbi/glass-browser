# Glass Browser

A lightweight Rust browser shell with a Liquid Glass interface powered by [rust-glass](https://github.com/MasterKPG/rust-glass).

## Requirements
- Rust 1.90+
- GPU with Vulkan, DirectX 12, or Metal support

## Run
```sh
cargo run --release
```

## Current scope
This is a UI prototype. It opens links through the system browser; tabs are shell tabs and do not embed webpages. Private browsing, tracking protection, and RAM controls are visual placeholders and do not yet affect browser data. The UI toolkit supports Windows, macOS, and Linux, subject to GPU driver support.
