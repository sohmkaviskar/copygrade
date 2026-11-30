# CopyGrade Technology Stack

Every technology listed below is verified from `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `ui/index.html`, and `CopyGradeV4.html`.

## Programming Languages

| Language | Role |
| :--- | :--- |
| **Rust (Edition 2021)** | Native desktop application entry point, Tauri command handler (`save_export`), and OS file I/O. |
| **JavaScript (ES6+)** | Client-side color-space math (sRGB ↔ CIE Lab), histogram/vectorscope analysis, 3D LUT synthesis, trilinear interpolation, UI state management, and Tauri IPC invocation. |
| **HTML5 & CSS3** | Application structure, responsive grid layout, custom pill sliders, color wheels, light/dark theming, and keyframe animations. |

## Frameworks & Runtimes

| Technology | Version / Details | Purpose |
| :--- | :--- | :--- |
| **Tauri** | `v2` (`tauri = "2"`, `tauri-build = "2"`, `tauri-cli 2.13.0`) | Lightweight Rust desktop application framework hosting the frontend in Microsoft Edge WebView2 and bundling Windows installers. |
| **Microsoft Edge WebView2** | System runtime (Windows) | Renders `ui/index.html`, executes Canvas 2D pixel processing, and bridges IPC calls to Rust. |

## Rust Crates & Libraries (`src-tauri/Cargo.toml`)

| Crate | Version | Purpose |
| :--- | :--- | :--- |
| `tauri` | `2` | Core Tauri application builder, window management, and `#[tauri::command]` IPC macro. |
| `tauri-build` | `2` | Compile-time build script (`build.rs`) generating Tauri context and Windows resource metadata. |
| `rfd` | `0.15` | Native OS Save File dialog (`rfd::FileDialog`) for `.cube`, `.png`, `.jpg`, `.webp`, and `.json` exports. |
| `serde` | `1` (`derive`) | Serialization/deserialization traits used by Tauri IPC payloads. |
| `serde_json` | `1` | JSON handling for Tauri IPC and configuration. |

## Browser / WebView APIs

| API | Purpose |
| :--- | :--- |
| **HTML5 Canvas 2D (`getImageData` / `putImageData`)** | Pixel-level sampling (`160px` wide analysis), real-time LUT application, waveform scope, RGB/Luma histograms, Lab vectorscope, and tone-curve charts. |
| **HTML5 `<video>` & `<img />`** | Media decoding, multi-timestamp video frame seeking (`seek()`), and playback loop (`requestAnimationFrame`). |
| **Pointer Events (`setPointerCapture`)** | Smooth dragging for pill sliders, 2D color wheels, and the floating Color Grade panel. |
| **Web Animations API (`element.animate`)** | Ripple feedback, particle bursts on Random Grade, and transition effects. |
| **Clipboard API (`navigator.clipboard.writeText`)** | Copies dominant palette hex colors on swatch click. |
| **Blob & Object URLs** | Fallback browser file downloads when running `CopyGradeV4.html` outside Tauri. |
| **Google Fonts (`Instrument Serif`)** | Optional webfont stylesheet in `<head>`, with `Georgia, 'Times New Roman', serif` local fallbacks. |

## Build & Packaging Tools

| Tool | Purpose |
| :--- | :--- |
| **Cargo & `rustc`** (`x86_64-pc-windows-msvc`) | Compiles the Rust binary (`copygrade.exe`) in release mode with MSVC. |
| **NSIS (`makensis`)** | Bundles `CopyGrade_4.0.0_x64-setup.exe` installer. |
| **WiX Toolset (`candle` / `light`)** | Bundles `CopyGrade_4.0.0_x64_en-US.msi` installer. |

## Backend, Database, and AI Services

- **Backend Server:** None. All color-grading computation runs locally on the user's machine.
- **Database:** None. State is held in memory (`S`, `U`, `R`) and optionally exported/imported as `.json` preset files.
- **AI Models / Cloud APIs:** None. Grade matching uses deterministic CIE Lab statistical matching and histogram CDF mapping.
