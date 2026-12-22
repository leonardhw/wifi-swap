# Wi-Fi Swap

A Windows 10/11 tray app that swaps between two saved Wi-Fi networks.

- **Left-click the icon** or press **Ctrl+Alt+W** to swap.
- **Right-click** to choose networks A and B, connect to any saved network, or start at sign-in.

| Icon | Meaning |
| --- | --- |
| Green A / orange B | On network A / B |
| Blue dot | On another network |
| Purple dots | Switching |
| Grey X | Not connected |

It only uses networks already saved in Windows, so it never sees passwords. Each
swap waits until the network is really joined, and retries once if it is not.

Settings are in `%APPDATA%\wifi-swap\config.json`. Restart the app after
changing `hotkey` there.

## Develop

    cargo test
    cargo build --release --target x86_64-pc-windows-gnu

Cross-compiling from macOS needs `brew install rustup mingw-w64` and
`rustup target add x86_64-pc-windows-gnu`.

On macOS and Linux the app runs with **simulated** networks, for working on the
tray only. A real backend would implement the `Wifi` trait in `src/platform/`.
