# Wi-Fi Swap

A tray app for Windows 10/11 and macOS that swaps between two saved Wi-Fi networks.

- **Left-click the icon** or press **Ctrl+Alt+W** to swap.
- **Right-click** to choose networks A and B, connect to any saved network, or start at sign-in.

| Icon | Meaning |
| --- | --- |
| Green A / orange B | On network A / B |
| Blue dot | On another network |
| Purple dots | Switching, or joined but not usable yet (macOS) |
| Grey X | Not connected |

It only uses networks already saved on the computer, so it never sees passwords. Each
swap waits until the network is really joined, and retries once if it is not. On macOS it
also waits for a network address before showing A or B.

Settings are in `%APPDATA%\wifi-swap\config.json` on Windows and
`~/.config/wifi-swap/config.json` on macOS. Restart the app after changing
`hotkey` there.

## Install on macOS

1. Open the DMG and drag **Wi-Fi Swap** to Applications.
2. Open it. macOS blocks it because it is not notarized by Apple.
3. If you trust this copy, go to **System Settings > Privacy & Security** and
   choose **Open Anyway**. Company-managed Macs may not allow this.
4. Allow **Location** when asked. macOS needs it to reveal the Wi-Fi name; the
   app never reads your location. Without it, swapping works but is unverified.
5. Right-click the icon and choose networks A and B. Join each one normally once
   first, so its login is saved.

## Develop

    cargo test
    cargo build --release --target x86_64-pc-windows-gnu
    packaging/macos/build.sh

Cross-compiling for Windows from macOS needs `brew install rustup mingw-w64` and
`rustup target add x86_64-pc-windows-gnu`. The DMG needs both the
`aarch64-apple-darwin` and `x86_64-apple-darwin` targets.

`cargo run --features demo` uses **simulated** networks on macOS, for working on
the tray only. Linux always does.
