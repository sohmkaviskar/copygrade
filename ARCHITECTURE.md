# CopyGrade Architecture

## Directory Structure

```text
CopyGrade/
├── CopyGradeV4.html                  # Original standalone single-file web app
├── ui/
│   └── index.html                    # Tauri frontend (CopyGradeV4 + native save_export hook)
└── src-tauri/
    ├── Cargo.toml                    # Rust package manifest & crate dependencies
    ├── Cargo.lock                    # Locked dependency graph
    ├── build.rs                      # tauri_build::build() entry point
    ├── tauri.conf.json               # Tauri v2 app, window, and bundle configuration
    ├── capabilities/
    │   └── default.json              # Tauri ACL capability permissions ("core:default")
    ├── icons/
    │   ├── icon.png                  # 256x256 RGBA application icon
    │   └── icon.ico                  # Multi-resolution Windows icon (16, 32, 48, 256)
    ├── src/
    │   ├── main.rs                   # Windows subsystem binary entry -> copygrade_lib::run()
    │   └── lib.rs                    # Tauri builder & save_export command implementation
    └── target/                       # Cargo build artifacts, copygrade.exe, and NSIS/MSI bundles
```

## Important Files and Modules

- **`src-tauri/src/main.rs`**: Sets `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` to suppress the console window in release builds and delegates to `copygrade_lib::run()`.
- **`src-tauri/src/lib.rs`**: Configures `tauri::Builder::default()`, registers the `save_export` command, and launches the Tauri runtime.
  - `save_export(filename: String, data: Vec<u8>) -> Result<bool, String>`: Extracts the file extension, configures `rfd::FileDialog` with a matching filter (`cube`, `png`, `jpg`/`jpeg`, `webp`, `json`), and writes the byte buffer via `std::fs::write`.
- **`src-tauri/tauri.conf.json`**: Points `build.frontendDist` to `../ui`, enables `withGlobalTauri: true` so `window.__TAURI__` is exposed to `ui/index.html`, defines a `1240×860` (`800×600` min) main window, and enables `nsis` and `msi` bundle targets.
- **`ui/index.html` & `CopyGradeV4.html`**: Contain the entire color-grading engine, UI components, and canvas rendering pipeline in a single HTML document.

## Major Components (Frontend Engine)

1. **Color Space & Statistics Engine (`toLab`, `fromLab`, `sample`, `accum`, `fin`)**:
   - Converts sRGB (`0–255`) to linear RGB and CIE `L*a*b*`.
   - Samples images or 5 video timestamps into a stats object (`h` luminance histogram, `hr`/`hg`/`hb` RGB histograms, `vs` Lab `a*b*` 32×32 density grid, `tz` shadow/mid/highlight zones, `pal` 12-bit quantized palette, `mL`, `sL`, `ma`, `mb`, `da`, `db`, `ch`, `p2`, `p98`, `pp`).
2. **LUT Synthesis Engine (`buildLUT`, `grade`, `parseCube`, `ext`)**:
   - Builds a 3D LUT (`Float32Array` of length `N³ × 3`, where `N` is `17`, `33`, or `65`).
   - Maps main luminance CDF `A.c` onto reference CDF `B.c` with 6 passes of 9-tap smoothing.
   - Transfers Lab `a*`/`b*` mean and spread (`ka`, `kb` clamped to `[0.4, 2.5]`) scaled by `strength` and `color` match.
   - Applies tonal adjustments (`gamma`, `exposure`, `contrast` around `pivot`, `shadows`, `highlights`, `blacks`, `whites`, `fade`), color adjustments (`tint`, `temp`, `sat`, `vib`, `hue`), primary color wheels (`grade()`), and optional external `.cube` blending (`ext()`).
3. **Real-Time Renderer (`render`, `applyLUT`, `loop`, `drawScope`, `amb`)**:
   - Downscales preview frames (`<=1100px` for images, `<=720px` for videos) onto `#co`, applies trilinear 3D LUT interpolation (`applyLUT`) into `#cg`, updates the waveform scope (`#sc`), and updates the ambient stage shadow.
4. **State & History Manager (`S`, `U`, `R`, `snap`, `go`)**:
   - Stores active media, stats, LUT buffer, slider values `S.v`, and wheel coordinates `S.w`, with a 60-entry undo/redo stack.
5. **Analysis & Export (`analyze`, `cmpHTML`, `gcv`, `save`)**:
   - Computes grade match scores (`score()`), renders diagnostic canvases, generates `.cube` text / canvas image blobs / JSON presets, and dispatches them to `save()`.

## Data Flow & IPC Communication

```text
User Drops Media / Adjusts Control
        │
        ▼
[sample() / accum()] ──► Main & Reference Stats (CIE Lab + Histograms)
        │
        ▼
[update() / buildLUT()]
  ├─ Immediate (rAF): 17³ preview LUT ──► [applyLUT()] ──► #cg Canvas + Scope
  └─ Debounced (220ms): N³ final LUT  ──► [applyLUT()] ──► #cg Canvas + [gStat() / analyze()]
        │
        ▼
User Clicks Export (.cube / PNG / JPG / WebP / JSON)
        │
        ▼
[save(blob, name)]
  ├─ If window.__TAURI__ present:
  │    blob.arrayBuffer() ──► IPC invoke('save_export', { filename, data })
  │                                 │
  │                                 ▼
  │                        [Rust: rfd::FileDialog::save_file() + std::fs::write()]
  └─ Else (standalone browser):
       URL.createObjectURL(blob) ──► <a download> click
```

## Important Technical Decisions

- **Single-File UI Preservation:** Keeping the entire frontend in `ui/index.html` (mirrored from `CopyGradeV4.html`) avoids a Node/bundler build step (`npm` is not required to build the desktop app) while preserving 100% parity with the standalone HTML version.
- **Two-Stage LUT Preview:** Computing a `17³` LUT (`4,913` entries) on `requestAnimationFrame` during slider/wheel drags keeps interaction responsive, while a `220ms` debounce builds the full `33³` (`35,937` entries) or `65³` (`274,625` entries) LUT for final preview and export.
- **Global Tauri API (`withGlobalTauri: true`):** Allows `ui/index.html` to detect `window.__TAURI__.core.invoke` without requiring ES module imports or a frontend bundler.
- **Native Export Bridge (`rfd`):** Using `rfd::FileDialog` in Rust provides a standard Windows Save As dialog with file-type filters instead of relying on WebView2's default browser download behavior.
