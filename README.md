# ZRAM Module

Standalone Android root module (KernelSU, APatch, or Magisk) extracted from [Sky Integrity Suite](https://github.com/AltafYafai/Sky-Integrity-Suite) for ZRAM & swap management.

## Features

- **ZRAM & Swap Inventory**: Inspect active ZRAM devices, swap partitions, compression algorithms, and memory statistics.
- **Runtime Configuration**: Resize ZRAM disks, switch compression algorithms, and tune swappiness/memory parameters.
- **Opt-in Boot Profiles**: Save validated ZRAM configurations and apply them automatically after boot (`boot-completed`).
- **WebUI**: Built-in WebUI for KernelSU / APatch (and Magisk via KSUWebUIStandalone / WebUI X).

## Building & Packaging

1. Build the Android `aarch64-linux-android` backend binary:
   ```bash
   cargo build --release --target aarch64-linux-android -p skyd
   ```
2. Build the WebUI:
   ```bash
   cd ui && pnpm install --frozen-lockfile && pnpm build
   ```
3. Package the flashable module ZIP:
   ```bash
   ./scripts/package-module.sh
   ```

## License

MIT — see [LICENSE](LICENSE).
