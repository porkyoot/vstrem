---
name: Solarized M3 Expressive VRM VTuber Studio
version: "1.0.0"
target_runtime: "Rust Native Desktop & VR Overlay (wgpu / Vulkan + Wayland / OpenXR + TUI)"
theme_default: "solarized-dark"
theme_alternate: "solarized-light"

colors:
  # Solarized Dark Base Surfaces (CIELAB L* symmetric)
  surface: "#002b36"                   # Base03 - Main 3D stage backdrop & Kitty TUI canvas
  surface_dim: "#00232c"               # Sub-Base03 step for deep modal scrims
  surface_alpha_checker_a: "#002b36"   # Transparency checkerboard tile A
  surface_alpha_checker_b: "#04313d"   # Transparency checkerboard tile B
  surface_container_lowest: "#032f3b"
  surface_container_low: "#04313d"
  surface_container: "#073642"         # Base02 - Navigation Rail, Inspector & Cards
  surface_container_high: "#0d404e"    # Nested tonal cards & inactive thick slider tracks
  surface_container_highest: "#134b5b" # Floating Toolbars & hovered VR hit-targets

  # Solarized Light Symmetry Tokens (Toggleable at runtime)
  light_surface: "#fdf6e3"             # Base3
  light_surface_container: "#eee8d5"   # Base2
  light_on_surface: "#073642"          # Base02
  light_on_surface_body: "#586e75"     # Base01

  # Content & Typography Foregrounds (WCAG AA compliant pairs on Base03/Base02)
  on_surface: "#eee8d5"                # Base2 - High-contrast headings & active readouts
  on_surface_body: "#93a1a1"           # Base1 - Primary UI labels & TUI standard output
  on_surface_variant: "#839496"        # Base0 - Secondary captions & inactive icons

  # Borders & Hairlines
  outline: "#657b83"                   # Base00 - Focused input outlines & curve axes
  outline_variant: "#586e75"           # Base01 - 1px subtle card borders & chip dividers

  # Semantic Material Design 3 Accents
  primary: "#2aa198"                   # Solarized Cyan - Active controls, VR laser focus, main curves
  on_primary: "#002b36"
  primary_container: "#0f4c4a"
  on_primary_container: "#eee8d5"

  secondary: "#859900"                 # Solarized Green - Secondary tonal actions, Apply to Live, Healthy status
  on_secondary: "#002b36"
  secondary_container: "#334406"
  on_secondary_container: "#eee8d5"

  tertiary: "#d33682"                  # Solarized Magenta - Expressive M3 highlights, Staged Drafts, LIVE PiP
  on_tertiary: "#002b36"
  tertiary_container: "#531b3b"
  on_tertiary_container: "#eee8d5"

  # Diagnostic, Spatial 3D & ANSI Terminal Accents
  warning: "#b58900"                   # Solarized Yellow - WARN logs & light cone guides
  orange_alert: "#cb4b16"              # Solarized Orange - Over-budget frame time alert
  error: "#dc322f"                     # Solarized Red - ERR logs & destructive resets
  violet_aux: "#6c71c4"                # Solarized Violet - Auxiliary OSC/IPC channel tags
  gizmo_x: "#dc322f"                   # X-Axis (Red)
  gizmo_y: "#859900"                   # Y-Axis (Green)
  gizmo_z: "#268bd2"                   # Z-Axis (Blue)

typography:
  font_family_primary: "Recursive"
  ui_casual:
    family: "Recursive"
    variation_settings: "'MONO' 0.0, 'CASL' 1.0, 'CRSV' 0.5, 'slnt' 0"
    weights:
      regular: 450
      medium: 550
      bold: 700
  telemetry_mono:
    family: "Recursive"
    variation_settings: "'MONO' 1.0, 'CASL' 0.5, 'CRSV' 0.5, 'slnt' 0"
    weights:
      regular: 450
      semibold: 600
  scale:
    headline_medium: { size: "24px", line_height: "32px", tracking: "-0.01em" }
    title_medium: { size: "18px", line_height: "24px", tracking: "0em" }
    body_large: { size: "16px", line_height: "24px", tracking: "0.01em" }
    label_large: { size: "15px", line_height: "20px", tracking: "0.01em" }
    mono_metric: { size: "14px", line_height: "20px", tracking: "0em" }

shapes:
  corner_none: "0px"
  corner_inner_split: "6px"            # Inner corners for Connected Button Groups & Segmented Chips
  corner_pressed_morph: "14px"         # M3 Expressive pressed squircle target
  corner_thumbnail: "18px"             # VRM & Prop preview cards
  corner_pip: "20px"                   # Floating Picture-in-Picture Live Monitor
  corner_card: "24px"                  # Inspector panels & Bento organism modules
  corner_pill: "9999px"                # Buttons, Floating Toolbars, Sliders & Chips

spacing:
  grid_unit: "8px"
  micro_gap: "4px"
  split_chip_gap: "3px"
  friend_tight: "8px"                  # Related label + control ("Best Friends")
  friend_group: "16px"                 # Intra-card control spacing
  section_gap: "24px"                  # Inter-card & HUD safe margin
  vr_min_hit_target: "56px"            # Mandatory minimum interactive height for VR raycasting
  floating_toolbar_height: "64px"
  nav_rail_width: "88px"
  inspector_width_compact: "320px"
  inspector_width_standard: "430px"

motion:
  spatial_spring_fast: { stiffness: 420, damping: 0.76, allow_overshoot: true }
  spatial_spring_default: { stiffness: 320, damping: 0.80, allow_overshoot: true }
  effects_spring_critically_damped: { stiffness: 500, damping: 1.0, allow_overshoot: false }

components:
  quarks:
    - material-symbols-rounded-variable
    - alpha-transparency-checkerboard
    - vr-raycast-hit-box
    - recursive-axis-interpolator
  atoms:
    - m3-expressive-decorator-button
    - m3-icon-button
    - unambiguous-m3-switch
    - thick-scroll-slider-track
    - comparator-operator-button
    - rounded-media-thumbnail
    - status-telemetry-badge
  molecules:
    - vr-stepper-slider-horizontal
    - vr-stepper-slider-vertical
    - discrete-notched-icon-slider
    - ghost-threshold-comparator-slider
    - exclusive-connected-button-group
    - custom-segmented-chip
    - unified-expression-detect-edit-tile
    - staging-commit-bar
  organisms:
    - m3-studio-navigation-rail
    - m3-expressive-floating-toolbar
    - collapsible-supporting-inspector
    - free-ratio-vrm-crop-viewport
    - live-stream-pip-monitor
    - gizmo-3d-transform-scale-armature
    - orbital-xy-direction-sphere
    - vrm-pedestal-turntable-preview
    - cielab-radial-luminance-color-picker
    - m3-spring-speed-curve-editor
    - compact-particle-fx-synthesizer
    - kitty-compatible-tui-log-terminal
---

> ARCHIVE DE RÉFÉRENCE VISUELLE — En cas de divergence, `.agents/architecture.md` et `.agents/adr/*` font foi.

## Overview & Design Philosophy

This Design System governs a native **Rust** 3D VRM VTuber Studio engineered simultaneously for **Desktop (mouse + scroll wheel)** and **VR Overlay interaction (OpenXR laser-pointer raycasting)**.

It merges three foundational pillars:
1. **Ethan Schoonover's Solarized Palette (CIELAB Perceptual Symmetry):** Eliminates VR lens glare and eye strain during long broadcasts while ensuring identical perceptual contrast lightness ($L^*$) across accents and native 16-color ANSI compatibility for embedded CLI/TUI logs.
2. **Material Design 3 Expressive (Rounded & Kinetic):** Uses tonal surface elevation (`Base03` $\rightarrow$ `Base02` $\rightarrow$ `#0d404e`), variable **Recursive Casual** typography, shape morphing on press (`9999px` pill $\rightarrow$ `14px` squircle), and physically modeled spring motion.
3. **Cognitive Disambiguation & Safe Live Staging (*Design for Ducks* Principles):** Strictly separates **Live On-Air State** from **Staged Draft Edits**. Aside from the direct *Live Studio* director view, modifying physics, bones, shaders, or ports previews inside a sandbox viewport while a floating **Picture-in-Picture (PiP) Live Monitor** proves the broadcast remains undisturbed until **Apply to Live Stream** is triggered.

---

## Colors & Tonal Hierarchy

* **Canvas & TUI Foundation:** Use **Deep Teal Base03 (`#002b36`)** for main workspace backdrops, curve coordinate grids, and the TUI terminal body.
* **Tonal Layering Over Drop Shadows:** Build depth through tonal steps rather than muddy black drop shadows:
  * Level 1 Panels (*Navigation Rail, Supporting Inspector*): **Elevated Slate Teal Base02 (`#073642`)**.
  * Level 2 Nested Module Cards: **Tonal Teal (`#0d404e`)** with optional `1px` **Muted Slate Base01 (`#586e75`)** hairline borders.
  * Level 3 Floating HUD Overlays: **`#134b5b`** (or `#073642` at `94%` alpha with backdrop blur).
* **Triadic Semantic Accents:**
  * **Primary — Solarized Cyan (`#2aa198`):** Active navigation pills, VR laser hover/focus rings, selected edit borders (`2px`), primary slider fills, and main Spring curves.
  * **Secondary — Solarized Green (`#859900`):** Secondary tonal actions, positive live telemetry (`PipeWire`, `DMA-BUF`, `OSC`, live detected expressions), Virtual Camera ON state, and the **Apply to Live Stream** commit CTA.
  * **Tertiary — Solarized Magenta (`#d33682`):** Expressive M3 highlights, **LIVE STREAM** PiP badges, **Staged / Unapplied Draft** indicators, active bone mirror links, threshold trigger handles, and Rim Light accents.
* **3D Spatial Convention:** X-Axis uses **Solarized Red (`#dc322f`)**, Y-Axis uses **Solarized Green (`#859900`)**, and Z-Axis uses **Solarized Blue (`#268bd2`)**.

---

## Typography (`Recursive` Single-Font Variable System)

A single variable font binary (`Recursive.ttf`) powers the entire Rust GPU text rasterizer (`cosmic-text` / `glyphon` / `vello`), eliminating multi-font fallback mismatches:

* **UI & Expressive Labels (`MONO=0.0, CASL=1.0`):** Friendly, rounded terminals matching the bubbly M3 Expressive geometry. Never set multi-word UI labels in `ALL CAPS` so word silhouettes remain scannable in VR headsets.
* **Telemetry, Math & Kitty TUI (`MONO=1.0, CASL=0.5`):** Enforces strict tabular character widths so changing FPS counters, Euler bone offsets (`Base + Offset`), CIELAB `L*a*b*` readouts, and Unicode TUI box-drawing frames (`╭───╮`) never cause layout jitter.
* **Line Length & Sizing:** Keep inspector descriptions under `60` characters per line and maintain `15px–16px` minimum body labels (`14px` minimum for monospace badges).

---

## Layout, Spacing & VR Ergonomics

* **Oversized VR Hit Targets:** Every interactive control (buttons, slider tracks, segmented chips, switches, gizmo grab spheres, comparator toggles) must enforce a minimum hit-target height of **`56px`** (`64px` for Floating Toolbars) to absorb OpenXR controller ray tremor.
* **Scroll-Wheel First:** All sliders (horizontal, vertical, discrete notched, ghost-threshold) and the CIELAB rotary luminance ring respond directly to mouse wheel / VR thumbstick scroll when hovered, without requiring drag-lock.
* **Spacing Friendship:** Group tightly bound elements (label + slider) at `8px`, sibling controls inside a module card at `16px`, and distinct module cards or floating HUD pods at `24px`.

---

## Atomic Design Component Catalog

### 0. Quarks & Decorators
1. **Dynamic Material Symbols Rounded:** Variable icon font supporting smooth transitions from resting (`FILL=0, wght=400, GRAD=0`) to hovered/active (`FILL=1, wght=600, GRAD=200`), increasing optical prominence without shifting layout bounds.
2. **Alpha Transparency Checkerboard (`surface-alpha-checkerboard`):** Reusable surface shader decorator alternating `#002b36` and `#04313d` rounded/crisp tiles behind any transparent VRM render, crop viewport, or color alpha swatch.
3. **VR Focus Halo:** `2px` outer ring in Solarized Cyan (`#2aa198`) appearing immediately on pointer ray entry.

### 1. Atoms
1. **M3 Expressive Decorator Button:** `56px` height, full pill (`9999px`) resting shape with leading rounded icon decorator; morphs dynamically into a `14px` squircle on press. Variants: *Primary Filled (Cyan)*, *Secondary Tonal (Green)*, *Tertiary Expressive (Magenta)*, and *Outlined (`#586e75`)*.
2. **M3 Icon Button:** `56px` circular/squircle button for compact toolbar actions and collapse chevrons.
3. **Unambiguous M3 Switch:** Oversized pill toggle (`56px` touch zone) with **zero internal ON/OFF text** (preventing state vs action ambiguity). Displays a crisp checkmark icon inside the active Cyan/Green thumb and pairs with an external left-aligned label.
4. **Thick Scroll Slider Track:** M3 Expressive `28px`-thick rounded bar with a clean vertical pill thumb cutout gap and floating `Recursive Mono` value badge.
5. **Comparator Operator Button:** `56px` square-rounded toggle button cycling mathematical trigger conditions (`≥` *Greater or Equal* vs `≤` *Less or Equal*).
6. **Rounded Media Thumbnail:** `18px–20px` rounded preview container (`16:9` or `1:1`) for VRM portraits, textures, and 3D props with bottom metadata pills.
7. **Status Telemetry Badge:** Compact pill tag with status dot (`●`) and tabular monospace text.

### 2. Molecules
1. **VR Stepper Slider (Horizontal & Vertical):** Combines a Thick Scroll Slider Track flanked by circular `[-]` and `[+]` fine-increment icon buttons at both ends (`+` top / `-` bottom in vertical orientation).
2. **Discrete Notched Icon Slider:** Snapped thick track with `3` to `6` detents (used for Aspect Ratios `21:9` $\rightarrow$ `9:16` and Wind presets), where each notch renders its own dedicated rounded icon and caption underneath.
3. **Ghost-Threshold Comparator Slider:** Specialized dual-value calibration molecule:
   * Leading `56px` **Comparator Button (`≥` / `≤`)**.
   * Non-interactive translucent **Ghost Fill Bar** (Cyan `#2aa198` at `35%` alpha) displaying live incoming raw tracking/blendshape telemetry in real time.
   * Interactive solid **Threshold Handle** (Magenta `#d33682`) flanked by `[-]` / `[+]` buttons, with a subtle shaded active trigger zone on the firing side of the handle.
4. **Exclusive Connected Button Group:** M3 Expressive mutually exclusive tab/mode selector (`56px` height). Outer ends use full pill corners (`28px`), adjacent internal seams use `6px–8px` corners with `2px–3px` gaps, and the active item expands slightly in width with `FILL=1` icon.
5. **Custom Segmented Chip:** Multi-part horizontal pill (`48px–56px` height) combining `Icon + Text` per segment, supporting three domain separator styles: (a) `1px` hairline divider, (b) centered dot separator, or (c) `3px` split-cut gap with `6px` inner corners.
6. **Unified Expression Detect & Edit Tile:** Dual-signal selector card solving live monitoring + editing in one footprint:
   * **Live Detection Signal:** Pulsing Secondary Green (`#859900`) dot + mini intensity bar when the user's face triggers the expression.
   * **Active Edit Target Signal:** `2px` Primary Cyan (`#2aa198`) border + `#0d404e` tonal fill indicating which expression's thresholds/curves are currently open in the inspector.
7. **Safe-Stream Staging Commit Bar:** Floating pill molecule displaying staged change count (Magenta dot), an outlined `Discard` button, and a Secondary Green (`#859900`) filled `Apply to Live Stream` CTA.

### 3. Organisms
1. **M3 Studio Navigation Rail:** `88px`-wide full-height left rail (`#073642`) housing: Top *Virtual Camera* toggle + *Inspector Collapse* button; Center 6 core destinations (*Live, Avatar, Face, Ambiance, Props & FX, System*); Bottom *Solarized Light/Dark* theme switch.
2. **M3 Expressive Floating Toolbar:** Elevated pill bar (`64px` height, horizontal or vertical) floating over the 3D stage for viewport camera controls, aspect-ratio notched sliders, or quick test triggers.
3. **Collapsible Supporting Inspector:** `320px–450px` rounded `24px` pane docked immediately right of the Navigation Rail, organizing domain controls into `2` to `4` clean `#0d404e` tonal cards.
4. **Free-Ratio VRM Crop Viewport:** Real-time 3D stage over the Alpha Checkerboard decorator, displaying broadcast-bound Cyan corner brackets dynamically locked to `21:9`, `16:9`, `4:3`, `1:1`, `9:16`, or `Free` ratios.
5. **Draggable Live Stream Picture-in-Picture (PiP) Monitor:** `260x148px` to `280x160px` rounded `20px` floating monitor anchored in the bottom-right corner of all staged configuration screens, showing the uninterrupted live broadcast feed with a Tertiary Magenta `● LIVE STREAM` badge and FPS counter.
6. **3D Transform, Scale & VRM Armature Gizmos:** VR-grabbable spatial widgets rendered inside the 3D scene:
   * *Translation & Scale:* Thick X/Y/Z arrows (`#dc322f` / `#859900` / `#268bd2`), axis scale cubes, and a central translucent Cyan sphere/ring for uniform scaling.
   * *Spherical Rotation:* Three thick cardinal orbit rings with angular offset wedge visualization (`Base + Offset`).
   * *VRM X-Ray Armature & SpringBones:* Rounded octahedral bone chains, Magenta joint spheres, and articulated physics collider capsules.
7. **Orbital XY 3D Direction Sphere:** Shaded trackball organism with equatorial grid lines and an illuminated directional cone vector pin to aim Camera orbit, Key Light angle, Studio Wind, or Particle drift force, paired with `Azimuth / Elevation` monospace pills.
8. **3D Avatar Pedestal Turntable Preview:** Graduated circular turntable platform under the avatar with scroll-reactive rotation speed (`0.5x`, `1.0x`) and Play/Pause pill.
9. **CIELAB Perceptual Radial Color Picker:** Custom two-part perceptual color organism:
   * *Outer Rotary Ring (`28px–32px` thick):* Circular scroll-and-drag radial slider controlling perceptual Luminance (`L*` `0` to `100`).
   * *Inner Chromatic Plane:* Smooth 2D `a*b*` disc/square (`green ↔ red`, `blue ↔ yellow`) with high-contrast reticle, paired with split current/staged alpha swatch and editable `L*`, `a*`, `b*`, `#HEX` pills.
10. **M3 Spring & Unity-Style Speed Curve Editor:** Rounded 2D coordinate graph (`Base03` grid) plotting spring overshoot or Bezier acceleration trajectories in thick Cyan (`#2aa198`) with oversized Magenta (`#d33682`) VR tangent handles and stiffness/damping sliders.
11. **Compact Particle FX Synthesizer:** High-expressivity 3-card particle editor (*1. Spawn & Lifetime*, *2. Velocity, Gravity & Orbital Force Over Time*, *3. CIELAB Color & Size Over Time*) coupled to a 3D wireframe Cone/Sphere/Box emitter gizmo.
12. **Kitty-Compatible CLI & TUI Log Terminal:** Monospace `Recursive Mono` console on pure `Base03 (#002b36)` combining GUI search, Segmented Level Filter Chips (`ALL, TRACE, DEBUG, INFO, WARN, ERROR`), multi-line click/VR selection (`Copy Selected`, `Copy All`), privacy-scrubbed `Export to Pastebin`, and native Unicode TUI dashboard rendering (`╭───╮`, braille/block meters, 16-color Solarized ANSI).

---

## Do's and Don'ts (Anti-Slop Guardrails)

* **DO** use authentic Solarized hex tokens exclusively (`#002b36`, `#073642`, `#2aa198`, `#859900`, `#d33682`, `#eee8d5`, `#93a1a1`).
* **DON'T** introduce pure black (`#000000`), pure white (`#FFFFFF`), generic SaaS neon purple gradients, or heavy blurred drop shadows.
* **DO** enforce `56px` minimum interactive heights and `[-]` / `[+]` stepper buttons on precision sliders for effortless VR controller pointing and scroll-wheel adjustment.
* **DON'T** place "ON / OFF" labels inside toggle switch tracks, and never mutate live broadcast parameters on configuration screens without showing the **Staging Commit Bar** + **Live PiP Monitor**.
* **DO** render all numeric readouts, ports, frame times, and CLI logs in `Recursive Mono` (`MONO=1.0`) so dynamic telemetry never shifts surrounding UI layout.