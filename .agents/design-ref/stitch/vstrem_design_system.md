---
name: "vstrem — Material Design 3 Expressive & Solarized Dark"
description: "Ergonomic VR-first and desktop 3D VTuber studio design system combining Material Design 3 Expressive shapes with the Solarized Dark palette and Recursive typography."
---

## Overview

**vstrem** is a lightweight 3D VTuber Studio engineered for both precision desktop mouse workflows and effortless VR laser-pointer control. The interface balances technical clarity with expressive, tactile ergonomics: every interactive target is oversized (56px to 64px height) with generous breathing room (12px–16px gaps) so raycasted VR pointers and desktop cursors hit targets without fatigue.

The visual identity pairs **Material Design 3 Expressive (M3E)** shape morphing—16px rounded squircles at rest transitioning to 9999px full pills when active—with the calm, high-contrast **Solarized Dark** palette and subtle glassmorphism overlays for floating stage controls. All interface copy is in French.

## Colors

Solarized Dark provides a low-glare, eye-comfort studio foundation (`#002B36` deep base and `#073642` elevated containers) that keeps the 3D VRM avatar stage as the undisputed focal point while maintaining WCAG AA/AAA legibility.

- **Primary (`#2AA198`):** Solarized Cyan for active navigation pills, VR comfort mode, interactive slider fills, and 2D polar vector handles.
- **Secondary (`#268BD2`):** Solarized Blue for secondary lighting controls and subtle telemetry accents.
- **Warning (`#B58900`):** Solarized Amber for active caution indicators and reset states.
- **Success (`#859900`):** Solarized Green reserved strictly for live pipeline status indicators (`PipeWire DMA-BUF • 60 FPS`).
- **Surface Tiers:** `#002B36` (`surface`) forms the stage and card wells; `#073642` (`surface-container`) forms the Navigation Rail, Inspector Drawer, and glassmorphic dock; `#586E75` (`outline`) provides crisp, low-glare dividers.

```yaml
colors:
  surface: "#002B36"
  on-surface: "#EEE8D5"
  on-surface-variant: "#93A1A1"
  surface-container-low: "#00212B"
  surface-container: "#073642"
  surface-container-high: "#0D4452"
  outline: "#586E75"
  outline-variant: "#2C4C54"
  primary: "#2AA198"
  on-primary: "#002B36"
  primary-container: "#0E4D52"
  on-primary-container: "#EEE8D5"
  secondary: "#268BD2"
  on-secondary: "#00222B"
  warning: "#B58900"
  on-warning: "#002B36"
  success: "#859900"
  on-success: "#002B36"
```

## Typography

**Recursive** serves as a unified variable font across all roles: clean geometric sans-serif (`MONO 0`) for French UI labels and section headers, and crisp monospace (`MONO 1`, `tabular-nums`) for numeric telemetry values, angles, percentages, and frame-rate badges.

```yaml
typography:
  headline-lg:
    fontFamily: "Recursive"
    fontSize: 24px
    fontWeight: 700
    lineHeight: 32px
    letterSpacing: -0.3px
  headline-md:
    fontFamily: "Recursive"
    fontSize: 20px
    fontWeight: 600
    lineHeight: 28px
    letterSpacing: -0.2px
  title-lg:
    fontFamily: "Recursive"
    fontSize: 18px
    fontWeight: 600
    lineHeight: 24px
    letterSpacing: 0px
  title-md:
    fontFamily: "Recursive"
    fontSize: 16px
    fontWeight: 600
    lineHeight: 22px
    letterSpacing: 0px
  body-md:
    fontFamily: "Recursive"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 20px
    letterSpacing: 0px
  label-lg:
    fontFamily: "Recursive"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 20px
    letterSpacing: 0.1px
  label-md:
    fontFamily: "Recursive"
    fontSize: 12px
    fontWeight: 600
    lineHeight: 16px
    letterSpacing: 0.2px
  mono-md:
    fontFamily: "Recursive"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 20px
    letterSpacing: 0px
    fontVariation: "'MONO' 1"
  mono-sm:
    fontFamily: "Recursive"
    fontSize: 12px
    fontWeight: 500
    lineHeight: 16px
    letterSpacing: 0px
    fontVariation: "'MONO' 1"
```

## Layout & Spacing

The application uses a persistent **3-Column Split-Stage Layout** locked to a `1600x960` desktop/VR workspace:
1. **Left Column (96px):** M3E Navigation Rail on `surface-container`.
2. **Middle-Left Column (440px):** Scrollable Contextual Inspector Drawer on `surface-container` housing `24px`-rounded inner cards on `surface`.
3. **Right Column (~1064px / ~68%):** Permanent 3D Preview Stage Canvas with framing guides, edge Zoom/FOV slider, and floating glassmorphic Camera Presets Dock.

All interactive controls enforce a minimum `56px` to `64px` hit target height with `12px` to `16px` gaps between adjacent controls.

```yaml
spacing:
  xs: 4px
  sm: 8px
  md: 12px
  lg: 16px
  xl: 24px
  2xl: 32px
  control-h: 56px
  control-h-lg: 64px
```

## Elevation & Depth

Hierarchy relies on **tonal layering** (`#002B36` base vs `#073642` elevated rail/drawer) paired with `1px` `outline` (`#586E75`) hairline dividers at subtle opacity. Floating stage overlays—specifically the bottom Camera Presets Dock and top-right telemetry pill—use **glassmorphism** (`#073642` at 75% opacity with `backdrop-blur-md` and a crisp `1px` `outline` border).

## Shapes

M3E **expressive shape morphing** communicates state at a glance, especially in VR:
- **At rest:** Interactive buttons, cards, and chips use `16px` (`lg`) squircle corners; inner inspector cards and floating docks use `24px` (`xl`).
- **Active / Selected:** Active navigation indicators, selected camera presets, active aspect ratios, and toggle pills morph into full `9999px` (`full`) pills.

```yaml
rounded:
  sm: 8px
  DEFAULT: 16px
  md: 16px
  lg: 24px
  xl: 24px
  full: 9999px
```

## Motion & Micro-interaction

State transitions are crisp and immediate for VR laser-pointer feedback. Shape morphing (squircle to pill) and color fills animate over `150ms` using an expressive decelerating curve, while slider thumbs and 2D polar vector handles track pointer movement in real time without lag.

```yaml
motion:
  state-change:
    duration: 150ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
  drawer-slide:
    duration: 250ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
```

## Voice & Content Strategy

All visible UI copy is written in clear, idiomatic **French** tailored to 3D VTubers and live streamers.
- **Capitalisation:** Title Case for section headers and preset names (`Ambiance & Environnement`, `Plan Large`); sentence case for descriptive labels (`Activer le vent`, `Couleur dominante de l'écran`).
- **Conciseness:** Short, scannable labels (1–3 words) that never wrap inside `56px` VR-ergonomic buttons.
- **Telemetry:** Monospace `tabular-nums` with explicit units (`35%`, `70%`, `60 FPS`, `135°`).

## Components

Component implementations live as individual HTML sticker sheet files in
`components/`. Each file contains the canonical, styled HTML components with
`<!-- COMPONENT: name -->` comment markers. Read each file before use.

- **Button** → `@components/button.html` — `button-primary`, `button-icon`, `button-with-icon`
- **Card** → `@components/card.html` — `card-elevated`, `card-action`, `card-interactive`, `card-interactive-2`
- **Chip** → `@components/chip.html` — `chip-action`, `chip-input`, `chip-with-icon`
- **Slider** → `@components/slider.html` — `slider-continuous`, `slider-discrete`, `slider-range`
- **Toggle** → `@components/toggle.html` — `toggle-standard`, `toggle-label`, `toggle-description`
