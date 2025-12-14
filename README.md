# Desk: High-Performance Remote Desktop (Rust + Swift)

**Desk** is a low-latency remote desktop system designed for 60 FPS performance over LAN/WAN. It uses a shared Rust core for networking and crypto, with native platform implementations for capture and rendering.

## Architecture

| Component | OS | Tech Stack | Responsibilities |
| :--- | :--- | :--- | :--- |
| **Core** | Shared | Rust | UDP Transport, Noise Protocol, Congestion Control |
| **Windows Agent** | Windows | Rust, WinAPI | DXGI Capture, NVENC Encoding, Input Injection |
| **macOS Controller** | macOS | Swift, Metal | VideoToolbox Decoding, Metal Rendering, Input Capture |

## Prerequisites

### Common
*   **Rust**: Stable toolchain (`rustup`).

### Windows (Agent)
*   **Windows 10/11**
*   **FFmpeg** (v6/v7) or NVIDIA Drivers for NVENC.

### macOS (Controller)
*   **macOS** 12.0+ (Monterey or later).
*   **Xcode** 14+.

## Build Instructions

### macOS Controller
We have provided a convenience script to build the Core library and link it to the Swift project.

```bash
./build_macos.sh
```

Or manually:
1.  Build Core: `cd core && cargo build --release`
2.  Copy Lib: `cp core/target/release/libcore.a macos-controller/libs/`
3.  Copy Header: `cp core/include/core.h macos-controller/Sources/CoreBridge/include/`
4.  Run: `cd macos-controller && swift run`

### Windows Agent
```powershell
.\build_windows.bat
```

Or manually:
1.  `cd windows-agent`
2.  `cargo run --release`

## Usage
1.  Start the **Windows Agent** on the host machine. It will listen on UDP `0.0.0.0:4000`.
2.  Start the **macOS Controller** on the client machine.
3.  Enter the Windows machine's IP address and click **Connect**.
