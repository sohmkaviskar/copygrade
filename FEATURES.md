# CopyGrade Features

All features listed below are verified directly against `CopyGradeV4.html`, `ui/index.html`, and `src-tauri/src/lib.rs`.

## Implemented Features

### 1. Media Loading ("The Gate" & "The Banner")
- **Main Media:** Supports drag-and-drop, file-picker click, or double-tap on the preview stage to replace media (`image/*` and `video/*`).
- **Reference Media:** Supports drag-and-drop or file-picker click for a reference image or video, with click-to-remove on the reference preview box.
- **Video Sampling & Playback:** Videos are muted, looped, and sampled at 5 positions (`10%`, `30%`, `50%`, `70%`, `90%` of duration) for statistical analysis. Includes Play/Pause toggle and `requestAnimationFrame` real-time LUT rendering during playback.

### 2. Interactive Preview Stage
- **Before/After Split Slider:** Range overlay (`#cmp`) clipping the graded canvas (`#cg`) against the original canvas (`#co`) with a draggable divider line and knob.
- **Hold to Compare:** Press and hold the `Hold to compare` button or the `\` (`Backslash`) key to temporarily hide the graded layer.
- **Final View:** Toggles `.final` mode to hide the split slider, tags, and divider for an unobstructed view of the graded output.
- **Live Luminance Scope:** Toggleable `300×124` waveform scope overlay (`#sc`) plotted in the bottom-left corner of the stage, with `0%`, `50%`, and `100%` reference lines.
- **Ambient Stage Glow:** Samples a `24×24` downscaled average color from the graded canvas every `90ms` to tint the stage drop shadow.

### 3. External `.cube` LUT Support ("The Scroll")
- **Parser (`parseCube`):** Parses `LUT_3D_SIZE`, `LUT_1D_SIZE`, `DOMAIN_MIN`, `DOMAIN_MAX`, and RGB float triplets, ignoring comments (`#`) and blank lines.
- **LUT Intensity Mix:** `extmix` pill slider (`0–100%`, default `100%`) blends the loaded external LUT with the internal grade via trilinear (3D) or linear (1D) interpolation.
- **Remove LUT:** Clears the attached `.cube` file and restores the internal-only grade.

### 4. Color Grading Controls ("The Lord")
- **4 Primary Color Wheels:** Interactive 2D vector wheels for `Lift`, `Gamma`, `Gain`, and `Offset`, each paired with a master luminance pill slider (`-100` to `100`). Double-click any wheel or pill slider to reset it to `0`.
- **Pivot & Color Boost:** `Pivot` (`0–100`, default `43.5`) controls contrast midpoint; `Color boost` (`0–100`, default `0`) boosts low-saturation regions while protecting already saturated colors.
- **Quick Presets:** `Teal & Orange`, `Film fade`, `Noir`, `Sunset`, and `Cool cine`.
- **15 Famous Looks:** Expandable grid (`Show all 15 looks` / `Show fewer`) with gradient swatches for `Portra 400`, `Velvia 50`, `Ektachrome`, `CineStill 800T`, `Blade Runner 2049`, `The Matrix`, `Grand Budapest`, `Mad Max`, `Clarendon`, `Dune`, `Amélie`, `Joker`, `Kodachrome 70s`, `Cyberpunk`, and `Bleach Bypass`.
- **Auto Balance:** Computes exposure, contrast, temperature, tint, and saturation adjustments from the main media's Lab statistics (`mL`, `sL`, `mb`, `ma`, `ch`).
- **Random Grade:** Applies randomized slider and wheel values accompanied by a multi-cursor burst animation (respects `prefers-reduced-motion`).
- **Pop-out Floating Panel:** Detachable, draggable, and resizable floating window for the Color Grade card (`Escape` or `Dock back` returns it to the layout).

### 5. Settings & Advanced Controls ("The Decree")
- **Strength (`0–100%`):** Master blend factor for both tone matching and color matching against the reference.
- **LUT Size:** Selector for `17³`, `33³` (default), or `65³` 3D LUT resolution.
- **15 Advanced Sliders:** `Exposure`, `Contrast`, `Highlights`, `Shadows`, `Whites`, `Blacks`, `Gamma`, `Temperature`, `Tint`, `Saturation`, `Vibrance`, `Hue shift`, `Fade` (`0–100`), `Tone match` (`0–100`, default `100`), and `Color match` (`0–100`, default `100`).
- **Full Reset:** Two-tap confirmation button (`Full reset` -> `Tap again to confirm`) that clears media, LUTs, presets, and history.

### 6. History & Live HUD
- **Undo / Redo:** Tracks up to 60 JSON state snapshots of `{v, w}` with top-bar buttons and `Ctrl+Z` / `Ctrl+Shift+Z` (`Cmd+Z` / `Cmd+Shift+Z`) shortcuts.
- **Interactive Adjustment HUD:** Displays parameter name, current value, and bidirectional/unidirectional progress bar while dragging sliders or wheels, dimming non-focused cards.

### 7. Deep Grade Analysis ("The Library")
- **Tab Switcher:** Inspect `Main`, `Reference`, or `Graded` statistics independently.
- **Histograms & Vectorscope:** 64-bin luminance + RGB channel line histogram (with crushed/clipped indicators) and 32×32 Lab `a*b*` vectorscope with a dashed skin-tone reference line.
- **Tonal Zones & Swatches:** Shadow/Midtone/Highlight color chips with hue labels, plus up to 5 dominant palette swatches (click any swatch to copy its `#rrggbb` hex code to clipboard).
- **Descriptive Tags & Metrics:** Auto-generated tags (e.g., `low-key`, `punchy contrast`, `split-toned`, `warm cast`) and key-value metrics (`Brightness`, `Contrast`, `Range`, `Warmth`, `Tint`, `Chroma`, `Dominant hue`, `Crushed / clipped`).
- **Grade Match Comparison:** Computes `Match before grade %` and `Match after grade %`, a metric-by-metric delta table (`Main`, `Graded`, `Reference`, `Off by`), and a 7-point tone curve overlay (`p2`, `p10`, `p25`, `p50`, `p75`, `p90`, `p98`).

### 8. Export ("The Pigeon Loft")
- **Format, Quality & Size Selectors:** Export images as `PNG`, `JPG`, or `WebP` (`100%`, `92%`, `80%`, `60%` quality; `Original`, `50%`, `25%` scale).
- **Export Targets:**
  - `Dispatch LUT (.cube)` — Exports `TITLE "CopyGrade"`, `LUT_3D_SIZE N`, domain bounds, and `N³` RGB triplets.
  - `Dispatch graded image` — Renders full-scale (or scaled) graded frame via `gcv()`.
  - `Dispatch before / after` — Renders a side-by-side `Before` / `After` composite image with labels.
  - `Dispatch preset (.json)` & `Load preset` — Saves and restores `{app: "CopyGrade", v, w}` JSON presets.
- **Native Desktop Save Dialog:** When running in Tauri, `save()` invokes Rust's `save_export` command to open a native Windows Save File dialog filtered by extension.

## Partially Implemented / Notes

- **Video Export:** CopyGrade samples and previews video in real time, and exports `.cube` LUTs or single-frame graded PNG/JPG/WebP snapshots from the current video frame; it does not transcode or export full video files.
- **External Font Loading:** The UI links to Google Fonts (`Instrument Serif`) with fallback to `Georgia, 'Times New Roman', serif` when offline.

## Planned Features

- No roadmap or planned-features document exists in the repository; future features are **not specified**.
