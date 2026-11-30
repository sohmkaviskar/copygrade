# CopyGrade

CopyGrade is a client-side color grading and 3D LUT generation application for images and videos, packaged as both a standalone single-file HTML web application (`CopyGradeV4.html`) and a native Windows desktop application built with Rust and Tauri v2 (`src-tauri/` + `ui/index.html`).

## Problem It Solves

Colorists, video editors, and photographers often want to match the tonal curve and color cast of a reference frame (such as a film still or reference photo) onto their own footage or photos, fine-tune the result with primary color wheels and tonal controls, and export a portable `.cube` 3D LUT for use in NLEs and grading tools—without uploading media to external servers or installing heavy studio suites.

## Solution

CopyGrade runs all image sampling, CIE Lab color-space matching, 3D LUT synthesis, real-time before/after previewing, and scope/histogram analysis locally in the browser or WebView2 runtime:

- **Automatic Grade Transfer:** Samples luminance histograms and CIE Lab (`L*a*b*`) mean/standard-deviation statistics from the main media and reference media, then computes a smoothed luminance tone-mapping curve and Lab chromaticity transfer.
- **Interactive Grading Controls:** Provides 4 primary color wheels (`Lift`, `Gamma`, `Gain`, `Offset`) with master sliders, 15 advanced tonal/color sliders, 20 built-in presets/looks, auto-balance, and external `.cube` LUT blending.
- **Native Desktop Packaging:** Wraps the UI in a Rust Tauri v2 application (`CopyGrade.exe`) with native Windows Save File dialogs (`rfd`) for exporting `.cube` LUTs, graded images, side-by-side comparisons, and JSON presets, plus NSIS and MSI Windows installers.

## Main Features

- **Media Input ("The Gate" & "The Banner"):** Drag-and-drop or file-picker loading for main and reference images or videos (videos are sampled across 5 timestamps: `10%`, `30%`, `50%`, `70%`, `90%`).
- **Real-Time Before/After Stage:** Split-screen comparison slider, hold-to-compare toggle (`\` key or button), final view toggle, and live luminance waveform scope overlay.
- **External LUT Blending ("The Scroll"):** Load 1D or 3D `.cube` LUT files with an adjustable intensity mix slider (`0–100%`).
- **Color Grading ("The Lord"):** 4 interactive color wheels (`Lift`, `Gamma`, `Gain`, `Offset`), `Pivot` and `Color boost` controls, 15 advanced sliders, 5 quick presets, 15 famous film/cinema looks, `Auto balance`, `Random` grade, and `Undo`/`Redo` history (up to 60 snapshots, `Ctrl+Z` / `Ctrl+Shift+Z`).
- **Deep Grade Analysis ("The Library"):** RGB + luminance histograms, Lab `a*b*` vectorscope with skin-tone line, 5-swatch dominant palette extraction (click to copy hex), tonal zone breakdown (shadows/mids/highlights), match score percentage, and tone curve comparison chart.
- **Export ("The Pigeon Loft"):** Export `17³`, `33³`, or `65³` 3D `.cube` LUTs, graded images (`PNG`, `JPG`, `WebP` at `100%`/`50%`/`25%` scale), side-by-side Before/After images, and `.json` presets.

## Technology Stack

- **Desktop Shell & Backend:** Rust (`edition = "2021"`), Tauri v2 (`tauri 2.x`), `rfd 0.15`, `serde` / `serde_json`
- **Frontend:** Vanilla HTML5, CSS3 (custom properties, light/dark `prefers-color-scheme`), and ES6+ JavaScript
- **Graphics & Media:** HTML5 `<canvas>` 2D API, `<video>` frame seeking, Web Animations API
- **Bundling & Installers:** `tauri-cli` (`v2.13.0`), NSIS (`x64-setup.exe`), WiX Toolset (`x64_en-US.msi`)

See [TECH-STACK.md](./TECH-STACK.md) for the full breakdown.

## How the Application Works

1. **Sampling:** When main or reference media is loaded, CopyGrade draws frames onto a `160px`-wide offscreen canvas, converts RGB pixels from sRGB to linear RGB and CIE `L*a*b*`, and accumulates a 256-bin luminance histogram, 64-bin RGB histograms, Lab `a*b*` means/standard deviations, 32x32 vectorscope grid, 3 tonal zones, and a 4096-bin quantized color palette.
2. **LUT Synthesis:** `buildLUT()` constructs an `N × N × N` (`17³`, `33³`, or `65³`) 3D RGB LUT by matching the main luminance CDF to the reference CDF (with 6 passes of 9-tap box smoothing), scaling and shifting Lab `a*`/`b*` channels, applying exposure/contrast/highlights/shadows/whites/blacks/gamma/fade/temperature/tint/saturation/vibrance/hue, applying primary wheels (`grade()`), and optionally blending an external `.cube` LUT (`ext()`).
3. **Preview & Export:** While dragging sliders or wheels, CopyGrade renders a fast `17³` LUT preview on `requestAnimationFrame` and then computes the selected `N³` LUT after a `220ms` debounce. Exports either trigger a native Windows Save File dialog via Tauri's `save_export` command or fall back to browser Blob downloads.

## Architecture Overview

- `CopyGradeV4.html` — Original self-contained single-file web application.
- `ui/index.html` — Desktop frontend asset (mirrors `CopyGradeV4.html` with `window.__TAURI__.core.invoke('save_export', ...)` integration in `save()`).
- `src-tauri/` — Rust Tauri v2 project (`Cargo.toml`, `tauri.conf.json`, `build.rs`, `capabilities/default.json`, `src/main.rs`, `src/lib.rs`, `icons/`).

See [ARCHITECTURE.md](./ARCHITECTURE.md) for directory layout, data flow, and internal design details.

## Installation and Setup

### Option 1: Windows Installer or Portable Executable
- Run the NSIS installer: `src-tauri/target/release/bundle/nsis/CopyGrade_4.0.0_x64-setup.exe`
- Or run the MSI installer: `src-tauri/target/release/bundle/msi/CopyGrade_4.0.0_x64_en-US.msi`
- Or launch the standalone executable directly: `src-tauri/target/release/copygrade.exe`

*(Requires Microsoft Edge WebView2 Runtime on Windows, which is pre-installed on Windows 10/11.)*

### Option 2: Build from Source
**Prerequisites:**
- Rust toolchain (`rustc` / `cargo`, `x86_64-pc-windows-msvc` target)
- Visual Studio C++ Build Tools (MSVC linker & Windows SDK)
- Tauri CLI v2 (`cargo install tauri-cli --version "^2" --locked`)

**Build command:**
```powershell
cargo tauri build
```
This compiles `src-tauri/target/release/copygrade.exe` and generates the NSIS and MSI installers under `src-tauri/target/release/bundle/`.

### Option 3: Standalone Browser Usage
Open `CopyGradeV4.html` directly in any modern Chromium, Firefox, or Safari browser—no build step or server required.

## Current Development Status

- **Status:** Functional release build (`v4.0.0`).
- **Verified:** Release executable (`copygrade.exe`), NSIS installer (`CopyGrade_4.0.0_x64-setup.exe`), and MSI installer (`CopyGrade_4.0.0_x64_en-US.msi`) built cleanly with `cargo tauri build`.
- **Notes:** No automated test suite is currently included in the repository.

## Screenshots

No screenshot files are currently stored inside the `CopyGrade` repository directory.
