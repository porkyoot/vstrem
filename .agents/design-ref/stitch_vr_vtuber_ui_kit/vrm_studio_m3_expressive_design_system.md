---
name: "VRM Studio M3 Expressive"
description: "Authentic Ethan Schoonover Solarized Dark design system with Material Design 3 Expressive rounded geometry and VR-ergonomic touch/laser targets for a 3D VRM VTuber Studio."
---

## Overview

VRM Studio M3 Expressive blends the calm, low-fatigue precision of Ethan Schoonover's Solarized Dark palette with the friendly, tactile warmth of Material Design 3 Expressive. Built for both Desktop mouse-wheel precision and VR laser-pointer ergonomics, every control uses generous 56px minimum interactive heights, oversized 24px container corners, full pill buttons, and clear tonal layering without heavy drop shadows or harsh pure black/white contrast.

## Colors

The palette preserves authentic Solarized Dark surfaces and accents:

- **Base03 (`#002b36`)**: Main canvas background (`surface`).
- **Base02 (`#073642`)**: Elevated card containers (`surface-container`).
- **Tonal Teal (`#0d404e`)**: Nested or active tonal containers (`surface-container-high`).
- **Base2 (`#eee8d5`)**: Warm cream primary headings and high-emphasis text (`on-surface`).
- **Base1 (`#93a1a1`)**: Crisp pewter body labels and secondary metadata (`on-surface-variant`).
- **Base01 (`#586e75`)**: Muted slate 1px structural borders (`outline`).
- **Primary Cyan (`#2aa198`)**: Primary active controls, active slider tracks, and VR laser-focus states (`primary`).
- **Secondary Green (`#859900`)**: Secondary tonal buttons, active segmented filters, and confirmed states (`secondary`).
- **Tertiary Magenta (`#d33682`)**: Expressive M3 highlights, badges, and staged/live accent pills (`tertiary`).

Pure black (`#000000`), pure white (`#FFFFFF`), and non-Solarized neon glows are strictly avoided.

```yaml
colors:
  surface: "#002b36"
  surface-container: "#073642"
  surface-container-high: "#0d404e"
  surface-container-highest: "#164d5c"
  on-surface: "#eee8d5"
  on-surface-variant: "#93a1a1"
  outline: "#586e75"
  outline-variant: "#274c57"
  primary: "#2aa198"
  on-primary: "#002b36"
  primary-container: "#00504b"
  on-primary-container: "#b2fff6"
  secondary: "#859900"
  on-secondary: "#191e00"
  secondary-container: "#2c3400"
  on-secondary-container: "#d7ee5e"
  tertiary: "#d33682"
  on-tertiary: "#FFFEFE"
  tertiary-container: "#640037"
  on-tertiary-container: "#ffd9e4"
  solarized-base3: "#fdf6e3"
  solarized-base00: "#657b83"
  axis-x: "#dc322f"
  axis-z: "#268bd2"
  warning: "#b58900"
  error: "#E46462"
```

## Typography

Recursive Casual (`Recursive` with `CASL` axis) brings a friendly, bubbly, rounded M3 Expressive personality to UI labels and headings, paired with `Recursive` Mono (`MONO` axis) for tabular numeric slider readouts and technical metadata. Multi-word labels avoid ALL-CAPS to keep the tone approachable and readable in VR headsets.

Icons: Material Symbols Rounded

```yaml
typography:
  display-md:
    fontFamily: "Recursive"
    fontSize: 32px
    fontWeight: 700
    lineHeight: 38px
    letterSpacing: -0.25px
  headline-md:
    fontFamily: "Recursive"
    fontSize: 22px
    fontWeight: 650
    lineHeight: 28px
    letterSpacing: 0px
  title-md:
    fontFamily: "Recursive"
    fontSize: 16px
    fontWeight: 600
    lineHeight: 22px
    letterSpacing: 0.1px
  body-md:
    fontFamily: "Recursive"
    fontSize: 14px
    fontWeight: 450
    lineHeight: 20px
    letterSpacing: 0.15px
  label-lg:
    fontFamily: "Recursive"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 20px
    letterSpacing: 0.1px
  label-sm:
    fontFamily: "Recursive"
    fontSize: 12px
    fontWeight: 550
    lineHeight: 16px
    letterSpacing: 0.2px
  mono-md:
    fontFamily: "Recursive"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 20px
    letterSpacing: 0px
  mono-sm:
    fontFamily: "Recursive"
    fontSize: 12px
    fontWeight: 550
    lineHeight: 16px
    letterSpacing: 0px
```

## Layout & Spacing

The 1440x1080 Desktop/VR Web Canvas uses a clean 2-column Bento grid with 24px outer padding and 20px grid gaps. Interactive controls maintain a minimum 56px height for reliable VR laser-pointer targeting and comfortable desktop mouse-wheel interaction, with 16px–24px internal card padding.

```yaml
spacing:
  gutter-xs: 4px
  gutter-sm: 8px
  gutter-md: 16px
  gutter-lg: 20px
  gutter-xl: 24px
  section: 32px
  page-margin: 24px
```

## Elevation & Depth

Hierarchy is expressed through Solarized tonal layering (`#002b36` -> `#073642` -> `#0d404e`) paired with crisp 1px `#586e75` (`outline`) or `#274c57` (`outline-variant`) borders. Heavy drop shadows and neon glow blurs are omitted so VR text and edges remain razor-sharp.

## Shapes

M3 Expressive shape language pairs oversized 24px container corners with full pill controls (`9999px`), 20px media preview thumbnails, and morphing 14px squircle pressed states. Connected button groups use 28px outer pill corners and 8px inner adjacent corners.

```yaml
rounded:
  xs: 6px
  inner: 8px
  squircle: 14px
  media: 20px
  card: 24px
  group: 28px
  full: 9999px
```

## Motion & Micro-interaction

Interactive feedback is immediate and tactile: pill buttons morph into 14px squircles on press, Material Symbols Rounded icons transition from unfilled weight 400 to filled weight 600 on VR laser-hover or active selection, and slider thumbs glide smoothly without layout shifts.

```yaml
motion:
  state-change:
    duration: 120ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
  shape-morph:
    duration: 160ms
    delay: 0ms
    timingFunction: cubic-bezier(0.34, 1.56, 0.64, 1)
```

## Voice & Content Strategy

Copy is warm, direct, and studio-authentic: sentence case or friendly title case, never ALL-CAPS on multi-word labels. Controls use concise VRM VTuber Studio terminology ("Full Body", "Upper Body", "Face Only", "Idle", "Calm", "Breeze", "Gust", "Storm", "Zero-G").

## Components

Component implementations live as individual HTML sticker sheet files in
`components/`. Each file contains the canonical, styled HTML components with
`<!-- COMPONENT: name -->` comment markers. Read each file before use.

- **Button** → `@components/button.html` — `button-primary`, `button-icon`, `button-with-icon`
- **Card** → `@components/card.html` — `card-elevated`, `card-action`, `card-interactive`, `card-interactive-2`
- **Chip** → `@components/chip.html` — `chip-action`, `chip-input`, `chip-with-icon`
- **Slider** → `@components/slider.html` — `slider-continuous`, `slider-discrete`, `slider-range`
- **Toggle** → `@components/toggle.html` — `toggle-standard`, `toggle-label`, `toggle-description`
