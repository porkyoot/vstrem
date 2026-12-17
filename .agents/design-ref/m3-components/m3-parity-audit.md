# Material Design 3 Expressive Parity Audit (`vstrem` vs `m3.material.io/components`)

> **Reference Images**: 36 official Material Design 3 component references scraped from `https://m3.material.io/components` into `.agents/design-ref/m3-components/` (see `index.json`).
> **Design Constraint**: All adjustments MUST preserve **VR-friendly `>= 56px` minimum hit targets** (`64px` for floating toolbars), **Solarized CIELAB `L*a*b*` tokens** (zero pure black/white, zero drop shadows — tonal elevation only), and **`Recursive` Variable Font** (`ui_casual` / `telemetry_mono`).

---

## 1. Atoms

### 1.1 `DecoratorButton` vs M3 [`buttons.png`](./buttons.png)
- **What M3 Expressive does**: Bold full-pill (`9999px`) resting shape that morphs cleanly into a rounded squircle (`14px`–`16px`) when pressed/selected; generous horizontal breathing room (`24px` left/right padding), optical icon-to-label gap (`8px`), crisp tonal fill hierarchy (Filled `primary` / Tonal `secondary_container` / Expressive `tertiary` / Outlined `1px outline`).
- **Current `vstrem` gap**: Fixed box width (`hit * 3.5 = 196px`) clips longer French labels (`"+ Importer un modèl"`, `"Annuler le brouil"`); Secondary Tonal variant lacks distinct `secondary_container` tonal fill vs outlined border; icon + label are slightly left-biased instead of optically centered.
- **Required adjustments (preserving `56px` height)**:
  1. Compute dynamic width from measured text + `48px` horizontal padding + `24px` icon + `8px` gap (minimum `112px`, `flex-grow: 1` when full-row inside inspector).
  2. Center `(icon + 8px gap + label)` optically inside the `56px`-tall pill.
  3. Differentiate `SecondaryTonal` with `secondary_container` fill + `on_secondary_container` foreground (matching M3 Tonal Button) and morph corner radius `9999px -> 14px` on `Pressed` / `Selected`.

### 1.2 `IconButton` & `ComparatorButton` vs M3 [`icon-buttons.png`](./icon-buttons.png)
- **What M3 Expressive does**: Distinct Standard, Filled, Tonal, and Outlined circular (`9999px`) icon buttons; when selected/toggled, morphs to a rounded squircle (`14px`–`16px`) with `FILL=1` icon weight transition; supports narrow/default/wide aspect variants.
- **Current `vstrem` gap**: Rendered as a uniform dark rounded square with small centered glyph and minimal visual contrast between resting, tonal, and selected states.
- **Required adjustments (preserving `56x56px` hit target)**:
  1. Default resting shape to a true `56x56px` circle (`radius = 28px`) and morph to `14px` squircle on `Pressed` / `Selected`.
  2. Scale Material Symbol glyph to `24px–26px` optical size inside the `56x56px` hit box (centered) with `FILL=0` resting -> `FILL=1, GRAD=+200` on hover/active.

### 1.3 `UnambiguousSwitch` vs M3 [`switch.png`](./switch.png)
- **What M3 Expressive does**: `52x32px` track with a `2px` outline border when OFF (smaller `16px` thumb) and solid Primary/Secondary fill when ON (`24px` thumb carrying a crisp `16px` checkmark icon, zero internal "ON/OFF" text), paired with a left-aligned external label in a full-width list row.
- **Current `vstrem` gap**: Rendered as a bare floating `112x56px` orphan toggle with **no external visible label**, oversized hollow spacing around the track, and uniform thumb size between OFF and ON.
- **Required adjustments (preserving `56px` VR hit target)**:
  1. Compose `UnambiguousSwitch` as a full-row composite (`min_height = 56px`, `width = 100%` of inspector inner width): left-aligned visible `label_large` text + right-aligned M3 switch visual (`56x34px` track inside the `56px` touch row).
  2. Animate/size thumb per M3 spec: `18px` outline-colored thumb when OFF (`2px` track border, `surface_container_highest` fill) -> `26px` `on_primary` thumb with crisp `Check` icon when ON (`primary` or `secondary` track fill).

### 1.4 `MaterialChip` vs M3 [`chips.png`](./chips.png)
- **What M3 Expressive does**: Compact `32px–36px` visual pill (`8px` corner radius) with `1px` `outline` when unselected, tonal `secondary_container` fill + leading `✓` checkmark (no border) when selected, `8px` icon-text gap, `16px` horizontal padding, and optional trailing `×` on Input chips.
- **Current `vstrem` gap**: Fixed width (`hit * 3.1 = 173px`) truncates labels or leaves excessive empty horizontal space; visual pill fills the full `56px` height making chips look like heavy rectangular buttons instead of crisp M3 chips.
- **Required adjustments (preserving `56px` VR hit target)**:
  1. Keep the interactive VR hit box at `56px` height, while centering the `36px–40px` visual chip pill (`8px` radius) vertically inside the `56px` hit target (identical to M3 touch-target padding!).
  2. Size chip width dynamically to `content_width + 32px` (+ icon/close widths) so text never truncates.

### 1.5 `AnchoredBadge` & `TelemetryBadge` vs M3 [`badges.png`](./badges.png)
- **What M3 Expressive does**: Small `6px–8px` solid dot or `16px`-tall pill (`9999px` radius, `error`/`tertiary` fill, high-contrast tabular count up to `999+`) anchored cleanly to the top-right corner of the icon glyph (not overlapping the icon center or label).
- **Current `vstrem` gap**: On `NavRail`, badges collide with destination icons and labels because the rail is compressed to `336px` height; on `TelemetryBadge`, fixed width (`252px`) doesn't hug content.
- **Required adjustments (preserving `56px` hit target)**:
  1. Anchor small dot (`8px`) and large count pill (`18px` tall, `4px` horizontal padding) strictly at `(icon_rect.max.x - 4, icon_rect.min.y - 2)` with a `2px` background cutout ring (`surface_container`) for crisp separation.
  2. Size `TelemetryBadge` to content (`dot + label + mono value + 24px padding`) with `Recursive Mono` (`MONO=1.0`) tabular numerals.

---

## 2. Molecules

### 2.1 `SliderMolecule` (All 4 Variants) vs M3 [`sliders.png`](./sliders.png)
- **What M3 Expressive does**: **Thick active track (`16px–24px` height, rounded outer ends, `2px` inner stop-indicator dot)** separated from the inactive track by a **clean `6px` gap flanking a tall `4px`-wide vertical pill handle** (`44px` tall), with a dedicated label + right-aligned value readout above the track and discrete tick dots for stepped sliders.
- **Current `vstrem` gap**: Rendered as an **empty `224x56px` outlined pill** with centered label text and ZERO track, ZERO active fill, ZERO vertical pill handle, ZERO `[-]`/`[+]` VR stepper buttons, ZERO discrete notch icons, and ZERO live Cyan ghost fill bar (vertical slider even clips `"Curseur de réglage"` vertically into `"ir de r"`!).
- **Required adjustments (preserving `56px` VR hit target)**:
  1. Compose every horizontal slider as a full-width two-row (or header + control) molecule inside the inspector:
     - **Header row**: Left visible `label_large` + Right `Recursive Mono` value badge (`"65%"`, `"+12.0°"`).
     - **Control row (`56px` height)**: `[ - ]` `56x56` circular/squircle stepper + M3 Expressive thick track (`24px` tall, active `primary` fill, `6px` cutout gap, `4x40px` vertical pill thumb, inactive `surface_container_high` track with end stop dot) + `[ + ]` `56x56` stepper.
  2. **Ghost-Threshold Comparator**: Leading `56x56` `≥`/`≤` `ComparatorButton` + translucent Cyan (`35%` alpha) live telemetry ghost bar inside the track + solid Magenta (`tertiary`) vertical handle + shaded active firing zone + `[-]`/`[+]` steppers.
  3. **Discrete Notched Icon Slider**: Thick snapped track with `3..=6` circular detent dots, active pill highlight, and dedicated icon + caption underneath each notch (`21:9`, `16:9`, `4:3`, `1:1`, `9:16`).
  4. **Vertical Slider**: `[ + ]` top `56x56` button + vertical thick track (`24px` wide, horizontal pill thumb with `6px` cutout gap) + `[ - ]` bottom `56x56` button, zero sideways clipped text inside the track.

### 2.2 `SegmentedGroupMolecule` vs M3 [`button-groups.png`](./button-groups.png) & [`segmented-buttons.png`](./segmented-buttons.png)
- **What M3 Expressive does**:
  - **Connected Button Group** (`button-groups.png`): Full-pill outer ends (`28px`), tight `2px–3px` gaps with `6px–8px` inner seam corners; active segment switches to full-pill (`9999px`) with bold `primary` fill and `FILL=1` icon and expands slightly (`+10%`) for kinetic emphasis.
  - **Segmented Button** (`segmented-buttons.png`): Shared `1px` `outline` capsule with `1px` vertical hairline dividers, `secondary_container` tonal fill + `✓` checkmark on selected segment.
- **Current `vstrem` gap**: Fixed per-segment width (`hit * 1.75 = 98px`) truncates French labels (`"✓ Flux PipeW"`, `"Images pa"`); all 4 variants render nearly identically with tiny inner boxes inside an outer border.
- **Required adjustments (preserving `56px` height)**:
  1. Size segments dynamically from text + icon widths (or `flex: 1` equal-width distribution across full container width).
  2. Implement true M3E connected geometry: `outer_radius = 28px`, `inner_radius = 6px`, `gap = 3px` for `ExclusiveConnected` (with selected item morphing to `radius = 28px`), and crisp `1px` hairline / centered dot / `3px` split-cut dividers for `CustomChip`.

### 2.3 `ExpressionDetectEditTile` & `StagingCommitBar` vs M3 [`cards.png`](./cards.png) & [`snackbar.png`](./snackbar.png)
- **What M3 Expressive does**: Filled/outlined tonal cards (`12px–24px` radius, `16px` internal padding, clean header + metric bar hierarchy); floating action bars (`snackbar` / `toolbars`) with generous horizontal padding so CTAs never truncate.
- **Current `vstrem` gap**: `ExpressionDetectEditTile` (`140x56px`) overflows its title text outside the right edge of its own card; `StagingCommitBar` (`294x56px`) clips `"Annuler le brouil"` and `"Appliquer au dir"`.
- **Required adjustments (preserving `56px` VR hit target)**:
  1. Widen `ExpressionDetectEditTile` to `min_width = 180px` (or `50%` 2-column grid in inspector), `height >= 72px`, with top row `[Green live dot + label + mono %]` and bottom `6px` rounded intensity progress bar (`2px` Cyan border when `is_edit_target`).
  2. Size `StagingCommitBar` dynamically (`>= 480px` or content-hug) as a `64px`-tall floating pill (`surface_container_highest`) with `[Magenta count pill] + [Outlined "Annuler le brouillon"] + [Secondary Green "Appliquer au direct"]`, zero truncation.

---

## 3. Organisms

### 3.1 `StudioNavRail` vs M3 [`navigation-rail.png`](./navigation-rail.png)
- **What M3 Expressive does**: Full-height vertical rail (`80px–88px` wide, `100%` viewport height) with top action cluster (menu/collapse + prominent FAB/Virtual Camera squircle `56x56`), vertically centered destinations each with a **`56x32px` (or `56x56px` VR) pill active indicator** (`primary_container` / `secondary_container` + `FILL=1` icon) and crisp `12px` label directly beneath, plus bottom-anchored utility button (Theme toggle).
- **Current `vstrem` gap**: Hardcoded height `hit * 6.0 = 336px` instead of `100%` window height (`1000px`), crushing all 6 destinations + top VCam/collapse + bottom theme toggle on top of each other so icons, badges, and text overlap unreadably.
- **Required adjustments (preserving `>= 56px` VR hit targets)**:
  1. Set `StudioNavRail` height to `100%` of viewport (`flex_shrink: 0`, `align_self: stretch`, `width: 88px`).
  2. Distribute 3 vertical flex groups (`justify-content: space-between`, `padding: 16px 8px`):
     - **Top**: `56x56` Virtual Camera squircle (`secondary` green when active) + `56x56` Inspector Collapse icon button.
     - **Center**: 6 destinations spaced evenly (`gap: 12px`), each `56px`-tall hit zone with `56x36px` active pill indicator (`primary_container`) + `24px` icon + `12px` caption underneath (zero overlap).
     - **Bottom**: `56x56` Solarized Dark/Light circular icon button.

### 3.2 `FloatingToolbar` vs M3 [`toolbars.png`](./toolbars.png)
- **What M3 Expressive does**: Elevated `64px`-tall floating pill (`radius = 9999px`, `surface_container_highest`) hovering cleanly with `16px–24px` safe margin over the stage canvas (absolute Z-layer, NEVER pushing the stage into a vertical flow), housing `56x56` icon buttons with `8px` gaps and optional vibrant detached FAB/action button.
- **Current `vstrem` gap**: Placed in normal flex flow below the stage viewport instead of floating over it; camera toolbar overflows past `x = 1600px` (`x = 1484, w = 214 -> 1698px`).
- **Required adjustments (preserving `64px` toolbar / `56px` buttons)**:
  1. Render `StageViewportSlot` as a full-bleed `flex_grow: 1, height: 100%` Z-base layer, and anchor HUD pods & `FloatingToolbar`s at absolute stage corners (`top-left`, `top-right`, `right-center`, `bottom-center`) with `16px` safe margin inside `0..stage_width` and `0..stage_height`.

### 3.3 `TonalInspectorCard` vs M3 [`side-sheets.png`](./side-sheets.png) & [`cards.png`](./cards.png)
- **What M3 Expressive does**: Full-height docked side sheet (`320px` compact / `430px` standard, `24px` corner radius, `Base02` tonal surface) with a clear header bar (`headline_medium` title + collapse chevron), grouping controls into nested Level 2 tonal cards (`#0d404e`, `16px` padding, `16px` vertical gap) where every full-row control stretches to `100%` of the card's inner width (`>= 85%` rule).
- **Current `vstrem` gap**: Inspector height shrinks to content (`744px` instead of `992px`), has no visible header title bar, and child controls use fixed pixel widths (`196px` / `224px`) leaving wasted space on the right.
- **Required adjustments**:
  1. Stretch inspector to full shell height (`height: 100%`, scrollable vertical body) with `headline_medium` title + collapse button header.
  2. Set `align_items: stretch` on inspector column and nested tonal cards so sliders, switches, segmented groups, and full-row buttons automatically fill `100%` of inner width.

### 3.4 Spatial & Specialty Organisms (`StageViewportSlot`, `OrbitalDirectionSphere`, `CielabRadialColorPicker`, `SpringSpeedCurveEditor`, `LivePiPMonitorFrame`, `KittyCompatibleTuiLogTerminal`)
- **Current `vstrem` gaps**:
  - `StageViewportSlot` is hardcoded to `364x224px` instead of filling `>= 60%` width and `>= 90%` height of the `1600x1000` canvas.
  - `OrbitalDirectionSphere` lacks equatorial wireframe meridians, illuminated directional cone pin, and `Azimuth / Elevation` `Recursive Mono` pills.
  - `SpringSpeedCurveEditor` renders a tiny curve box without `Base03` coordinate grid lines or oversized Magenta VR tangent handles (`>= 56px` grab zone).
  - `LivePiPMonitorFrame` sits in normal flow instead of anchored `bottom-right` (`260x148px`, `20px` radius, Magenta `● LIVE` badge + `Recursive Mono` FPS).
  - `CielabRadialColorPicker` renders well (high-res `WGSL` SDF disc + `L*` ring + `L* a* b* #HEX` readout!) — only needs compact sizing when hosted inside the Live Studio top-left Environment Pod so the pod stays within `~340x110px`.

---

## 4. Prioritized Remediation Roadmap (for Phase 2.5-B / 2.5-C)

| Priority | Target | Fixes Strict Audit Rule(s) | M3 Reference |
| :--- | :--- | :--- | :--- |
| **P0** | Full-height `StudioNavRail` (`88x100%`) + Full-bleed `StageViewportSlot` / TUI (`flex_grow: 1, 100%`) + Absolute Z-layer HUDs & PiP | `ShellOccupationViolation`, `WindowBoundsOverflow` | `navigation-rail.png`, `toolbars.png`, `side-sheets.png` |
| **P0** | Composite `SliderMolecule` (header label + value + thick track + cutout handle + `±` steppers / notches / ghost bar) & `UnambiguousSwitch` (full-row label + M3 thumb) | `OrphanControlViolation`, `InspectorWidthWasteViolation` | `sliders.png`, `switch.png` |
| **P1** | Content-measured widths + `align_items: stretch` for `DecoratorButton`, `MaterialChip`, `SegmentedGroupMolecule`, `StagingCommitBar`, `TelemetryBadge` | `TextTruncationViolation`, `InspectorWidthWasteViolation` | `buttons.png`, `chips.png`, `button-groups.png`, `segmented-buttons.png` |
| **P2** | Optical M3 Expressive polish (circle -> squircle `IconButton` morph, `36px` visual `MaterialChip` centered in `56px` VR hit box, `AnchoredBadge` cutout ring, `OrbitalDirectionSphere` & `SpringSpeedCurveEditor` detail) | Visual fidelity parity | `icon-buttons.png`, `badges.png`, `cards.png` |
