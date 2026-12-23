<img src="assets/app.svg" width="96" alt="">

# Wi-Fi Swap

A tray app for Windows 10/11 and macOS that swaps between two saved Wi-Fi networks.

- **Left-click the icon** or press **Ctrl+Alt+W** to swap.
- **Right-click** to choose networks A and B, connect to any saved network, or start at sign-in.

| Icon | Meaning |
| --- | --- |
| <img src="assets/tray-a-64.png" width="24" alt="Green A"> <img src="assets/tray-b-64.png" width="24" alt="Orange B"> | On network A / B |
| <img src="assets/tray-other-64.png" width="24" alt="Blue Wi-Fi fan"> | On another network, or its name is hidden |
| <img src="assets/tray-switching-64.png" width="24" alt="Purple swap arrows"> | Switching, or joined but not usable yet (macOS) |
| <img src="assets/tray-disconnected-64.png" width="24" alt="Grey crossed-out Wi-Fi fan"> | Not connected |

It only uses networks already saved on the computer, so it never sees passwords. Each
swap waits until the network is really joined, and retries once if it is not. On macOS it
also waits for a network address before showing A or B.

Settings are in `%APPDATA%\wifi-swap\config.json` on Windows and
`~/.config/wifi-swap/config.json` on macOS. Restart the app after changing
`hotkey` there.

## Install on Windows

1. Download `wifi-swap-<version>-windows-x64.zip` from
   [Releases](https://github.com/leonardhw/wifi-swap/releases).
2. Unzip it somewhere permanent and run `wifi-swap.exe`.
3. The exe is not signed, so SmartScreen may warn. Choose **More info > Run anyway**
   if you trust this copy.
4. Right-click the icon and choose networks A and B.

## Install on macOS

1. Download the DMG from
   [Releases](https://github.com/leonardhw/wifi-swap/releases), open it and drag **Wi-Fi Swap** to Applications.
2. Open it. macOS blocks it because it is not notarized by Apple.
3. If you trust this copy, go to **System Settings > Privacy & Security** and
   choose **Open Anyway**. Company-managed Macs may not allow this.
4. Allow **Location** when asked. macOS needs it to reveal the Wi-Fi name; the
   app never reads your location. Without it, swapping works but is unverified.
5. Right-click the icon and choose networks A and B. Join each one normally once
   first, so its login is saved.

## Develop

    cargo test
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo clippy --all-targets --features demo -- -D warnings
    cargo clippy --all-targets --target x86_64-pc-windows-gnu -- -D warnings
    cargo build --release --target x86_64-pc-windows-gnu
    packaging/macos/build.sh

Cross-compiling for Windows from macOS needs `brew install rustup mingw-w64` and
`rustup target add x86_64-pc-windows-gnu`. The DMG needs both the
`aarch64-apple-darwin` and `x86_64-apple-darwin` targets.

`cargo run --features demo` uses **simulated** networks on macOS, for working on
the tray only. Linux always does.

The icons are rendered from the SVGs in `assets/` and committed. After changing
one, run `assets/render.sh` (macOS and Node.js).

## Release

1. Set the version in `Cargo.toml`, run `cargo build` to update `Cargo.lock`, and
   commit both.
2. Optionally run the **Release** workflow by hand. It builds the downloads but
   does not publish them.
3. Tag that commit `v<version>` and push the tag. The workflow publishes the
   Windows zip, then adds the macOS DMG once a Mac runner has built it. If none
   is available, rerun the failed job later.

## Licence

[MIT](LICENSE)
