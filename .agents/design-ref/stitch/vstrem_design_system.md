---
name: "vstrem — Material Design 3 Expressive, Solarized CIELAB & VR Atomic Design System"
description: "Zero-clipping, VR-first and desktop 3D VRM studio design system built on M3 Foundations/XR Orbiters, Design for Ducks UI/UX laws, Solarized CIELAB tokens, and strict Atomic Design."
---

## 1. Overview & Architectural Alignment

**vstrem** is an ultra-lightweight 3D VRM VTuber studio engineered for precision desktop mouse workflows (`48dp` targets) and effortless VR laser-pointer operation (`64dp` targets + `8dp` pointer hysteresis).

This directory hosts the **self-contained, offline-capable Atomic Design reference prototype**:
- **Interactive 6-Destination Studio App**: `index.html` (`?nav=direct|avatar|visage|ambiance|props|systeme&density=desktop|vr-comfort&theme=solarized-dark|solarized-light&locale=fr-FR|en-US`)
- **Atomic Design Workbench**: `workbench.html`
- **Canonical Sticker Sheets**: `components/atoms.html`, `components/molecules.html`, `components/organisms.html`

## 2. Three-Tier Design Tokens (`tokens/tokens.css`)

Mirrors `tokens/palette.cielab.toml` and `tokens/m3e.dimensions.toml` across Material Design 3's three token tiers:

1. **Reference Tokens (`--vs-ref-*`)**: Canonical CIELAB D65 (`L*a*b*`) -> sRGB Solarized Dark & Light values, 8-point spacing scale (`4, 8, 12, 16, 24, 32`), radii (`8, 16, 24, 9999`), `Recursive` variable font axes (`MONO`, `CASL`), and expressive cubic-bezier curves.
2. **System Tokens (`--vs-sys-*`)**: Live context resolution across:
   - `data-theme="solarized-dark" | "solarized-light"` (every foreground/background pair verified WCAG 2.2 AA `>= 4.5:1` text and `>= 3.0:1` interactive outlines, with low-halation dark surfaces).
   - `data-density="desktop" | "vr-comfort"` (`48dp` / `104px` rail / `0dp` hysteresis vs `64dp` / `112px` rail / `8dp` pointer deadzone + EMA stabilizer).
   - `data-motion="expressive" | "reduced"` (instant `0ms` transitions for WCAG 2.2 `prefers-reduced-motion`).
3. **Component Tokens (`--vs-comp-*`)**: Scoped tokens for `nav-rail`, `inspector`, `card`, `btn`, `orbiter`, and `focus-ring`.

## 3. Zero-Clipping Spatial Layout & Clean VR Orbiters

Follows M3's **Supporting Pane / Split-Stage** scaffold and M3 Android XR **Spatial Panel** guidelines (`1024×720dp` minimum comfortable panel at `1.75m`, central `41°` FoV, `-5°` eye level):

1. **Column 1 — Left M3E `NavRail` (`104px` Desktop / `112px` VR Comfort)**:
   - Houses **8 vertical controls max**: Top `Collapse Drawer` button + scrollable `<nav>` with **6 destinations** (`Direct`, `Avatar`, `Visage`, `Ambiance`, `Props & FX`, `Système`) + Bottom `VR 64dp` quick-switch (`574px` total in VR mode -> zero clipping even at `720p`).
   - `88px` (Desktop) / `96px` (VR) inner label width fits every French/English label on a single crisp line without truncation.
2. **Column 2 — Contextual `InspectorDrawer` (`432px` Desktop / `460px` VR Comfort, Collapsible)**:
   - Sticky header with icon-only `Reset` button (preventing `<h1>` wrapping) + sticky M3E Connected Button Group `SubTabBar` for progressive disclosure + `scrollbar-gutter: stable` body with 2-column safe metric grids and fluid `aspect-square` 2D polar/CIELAB discs.
3. **Column 3 — Primary Stage Workspace (`grid-template-rows: auto minmax(0, 1fr) auto`)**:
   - **Clean VR Orbiters Law**: Zero duplicate `DMA-BUF` PiP thumbnails and zero Inspector-echo bottom docks.
   - **Row 1 (Top Status Row)**: Framing/Rule-of-Thirds chip (+ contextual `Ambiance` vector badge only on View 4) on the left; interactive **`PipelineStatusOrbiter`** (`Cam Virt. DMA-BUF • 60 Hz • 1.8 ms`) on the right.
   - **Row 2 (Container-Query 3D Stage Frame)**: Uses `cqw`/`cqh` container units so `16:9`, `9:16`, `1:1`, and `4:3` frames fit 100% inside the stage slot with `0px` vertical or horizontal overflow.
   - **Row 3 (Bottom Unified Camera Orbiter)**: Single centered M3E floating toolbar (`5 Camera Presets` + `4 Canonical Aspect Ratios` + `Persp/Ortho` + `- / FOV / +` + `Recenter`), automatically hidden on View 6 (`Système` 2D daemon log console).

## 4. Shape Morphing & VR Interaction Laws

- **Single-Line Pill Morphing Only**: Single-row buttons, choice chips, and `NavRail` pills morph `16px` squircle -> `9999px` full pill when active. **Multi-line cards (`VsCheckCard`) never use `9999px`** (preventing semicircle corner text clipping); they use `20px -> 16px` container morph + `2px primary` border + `check` badge.
- **Unambiguous Switches & Choice Groups**: Binary switches (`role="switch"`) embed a `check` / `minus` glyph inside the thumb; multi-option choices use M3E Connected Button Groups (`role="radiogroup"` / `role="tablist"`) with an explicit active `check` icon.
- **VR Tremor Mitigation**: Every continuous slider is flanked by `-` / `+` discrete stepper buttons (`48dp` / `64dp`), and 2D Polar / CIELAB / Stage Orbit drags pass through `stabilizeVrPointer` (`8dp` hysteresis deadzone + EMA filter).

## 5. Consolidated 6-Destination Information Architecture

| # | NavRail Destination | Sub-Tabs (Progressive Disclosure) | Stage Scope |
| :--- | :--- | :--- | :--- |
| **1** | **Direct** | *(Single cockpit)* Stream DMA-BUF status, 2×2 Quick Emotion Pad, Quick Alerts & Stop FX / Recenter | Stage 2 MVP |
| **2** | **Avatar** | `Modèles` (MVP) • `Suivi & Rig` (MVP) • `Physique` (MVP) • `Os & Shader` (Stage 3) | Stage 2 + 3 |
| **3** | **Visage** | `Expressions` + Auto-Blink (MVP) • `Éditeur` (Stage 3) • `Maillage` 468 pts (Stage 3) | Stage 2 + 3 |
| **4** | **Ambiance** | `Lumière CIELAB` (MVP) • `Vent Polaire` 2D (MVP) *(deduplicated)* | Stage 2 MVP |
| **5** | **Props & FX** | `Catalogue` Props & Stage FX (Stage 3) • `Gizmo 3D` X/Y/Z & Particules (Stage 3) *(zero audio SRP)* | Stage 3 |
| **6** | **Système** | *(Single cockpit)* 2×2 Runtime Telemetry, Density/Theme/Locale/WCAG Prefs, Full-Stage 2D Logs | Stage 2 MVP |
