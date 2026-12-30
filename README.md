# Echat

Echat is a dark, neutral chat client built with Rust and GPUI Kit. One shared interface and domain model power two application targets: a native desktop GUI and a browser build compiled to WebAssembly.

## Workspace

```text
apps/
  desktop/       Native GPUI application
  web/           WebAssembly entry point and Trunk web shell
crates/
  echat-core/    Conversation and message domain logic
  echat-ui/      Shared GPUI interface and application bootstrap
```

The domain crate has no UI dependency. The shared UI crate is reused by both app targets, so the desktop and web builds do not fork their behavior.

## Run the desktop app

Install the stable Rust toolchain and the native Linux libraries required by GPUI, then run from the workspace root:

```sh
cargo run -p echat-desktop
```

## Run the WebAssembly app

Install the WASM target and [Trunk](https://trunkrs.dev/):

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cd apps/web
trunk serve
```

Create optimized, deployable web assets with:

```sh
cd apps/web
trunk build --release
```

To compile only the Rust/WASM library without generating the JavaScript loader and static web shell:

```sh
cargo build -p echat-web --target wasm32-unknown-unknown
```

## Verify

```sh
cargo fmt --check
cargo test --workspace
cargo build -p echat-desktop
cargo build -p echat-web --target wasm32-unknown-unknown
```

## Current scope

The prototype supports searching and filtering conversations, selecting a chat, and sending local in-memory messages with Enter or the send button. It does not yet include accounts, remote delivery, persistence, synchronization, calling, attachments, or end-to-end encryption.

The settings dialog shows the app version and links to the latest GitHub Release for manual updates. The web build takes updates from the deployed site and applies them after a browser reload.

Release automation packages desktop binaries for Linux x86_64/ARM64, Windows x86_64/ARM64, and macOS Intel/Apple Silicon, plus a deployable WASM web bundle. Unix binaries are `.tar.gz`; Windows binaries are `.zip`. Android and iOS are intentionally not listed as build targets yet: GPUI Kit requires an application-provided mobile platform backend, which this project does not implement. Signed mobile/store packages also need platform signing credentials and provisioning profiles.
