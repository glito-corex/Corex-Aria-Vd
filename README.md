# Corex-Aria-VD

**Corex-Aria-VD** is a desktop application built with Tauri 2 and Rust. It provides a dedicated Windows application for accessing the [Perchance Corex-Aria-VD](https://perchance.org/corex-aria-vd) website.

The application was originally developed with Electron and has since been migrated to Tauri to reduce application overhead and use the native WebView2 runtime available on Windows.

## Features

- Dedicated desktop window for Perchance.
- Built with Tauri 2 and Rust.
- Uses Microsoft Edge WebView2 instead of bundling Chromium.
- Custom User-Agent identification.
- Single-instance application support.
- External HTTP and HTTPS links open in the default browser.
- Microphone access is disabled.
- Custom keyboard shortcuts.
- Configurable WebView2 browser arguments.
- Native Windows executable and NSIS installer.

## Technologies

| Technology | Purpose |
|---|---|
| Rust | Native application backend |
| Tauri 2 | Desktop application framework |
| WebView2 | Web content rendering |
| JavaScript | Website interface modifications |
| NSIS | Windows installer generation |

## Project Structure

```text
Corex-Aria-VD/
│
├── ressources/
│   ├── corex_aria.ico
│   └── disabled
│
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   └── lib.rs
│   │
│   ├── capabilities/
│   ├── icons/
│   ├── Cargo.toml
│   └── tauri.conf.json
│
├── web/
│   └── index.html
│
├── index.js
├── package.json
└── package-lock.json
```

## Window Configuration

| Property | Value |
|---|---|
| Default width | 1000 px |
| Default height | 700 px |
| Minimum width | 700 px |
| Minimum height | 550 px |
| Resizable | Yes |
| Application version | 1.1.0 |

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| F5 | Reload the application |
| Ctrl + R | Reload the application |
| Ctrl + Shift + R | Reload the application |

## Requirements

To build the application from source, you need:

- Windows 10 or later.
- Rust and Cargo.
- Node.js and npm.
- Microsoft C++ Build Tools.
- WebView2 Runtime.
- NSIS (for generating the installer).

## Building from Source

Clone the repository:

```bash
git clone https://github.com/glito-corex/Corex-Aria-VD.git
cd Corex-Aria-VD
```

Install the dependencies:

```bash
npm install
```

Run the development version:

```bash
npm run dev
```

Build the production version:

```bash
npm run build
```

## Build Output

After a successful production build, the generated files are located in:

```text
src-tauri/
└── target/
    └── release/
        ├── corex-aria-vd.exe
        └── bundle/
            └── nsis/
                └── Corex-Aria-vd_1.1.0_x64-setup.exe
```

The installer is generated using NSIS.

## Migration from Electron to Tauri

Corex-Aria-VD was migrated from Electron to Tauri 2.

The migration replaces the Electron desktop runtime with a Rust-based backend and the native Windows WebView2 runtime.

The original website modifications are retained through `index.js`, which is injected into the WebView during initialization.

The new architecture reduces the application footprint by avoiding the need to distribute a separate Chromium runtime.

## License

MIT License.

## Website

[Perchance - Corex-Aria-VD](https://perchance.org/corex-aria-vd)
