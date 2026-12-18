# SITE.md — VRM VTuber Studio Architecture & Screen Constitution

> ARCHIVE DE RÉFÉRENCE VISUELLE — En cas de divergence, `.agents/architecture.md` et `.agents/adr/*` font foi.

## 1. Project Identity & Rust Technical Stack

* **Application Type:** Native 3D VRM (`0.x` & `1.0`) VTuber Broadcast & VR Overlay Studio.
* **Design System:** `DESIGN.md` — Ethan Schoonover Solarized (Dark/Light) $\times$ Material Design 3 Expressive Rounded $\times$ `Recursive` Variable Font (`CASL` + `MONO`).
* **Target Rust Architecture:**
  * **Rendering & 3D Viewport:** `wgpu` (Vulkan backend on Linux) rendering VRM meshes, `MToon` shaders, SpringBone physics, particle instancing, 3D gizmos, and zero-copy texture export.
  * **Linux Media & VR Integration:** `pipewire` + Linux `DMA-BUF` (`DRM FourCC AB24/RGBA`) zero-copy video output to OBS / Wayland compositor; `openxr` overlay/input raycasting for VR laser-pointer operation; Unix Domain Socket / shared-memory `IPC` between the headless real-time render daemon and the GUI/TUI frontend.
  * **Tracking & Networking:** Asynchronous UDP `rosc` (OSC In/Out for VRChat, Project Babble, SteamVR/Monado trackers, MediaPipe) + per-channel **Kalman filter** state estimators.
  * **Dual UI / TUI Parity:** Same daemon telemetry and log ring-buffer feeds both the GUI **Kitty-compatible TUI Terminal Organism** (ANSI Solarized + Unicode box-drawing via `ratatui`-compatible layout cells) and native CLI `--tui` mode.

---

## 2. Global Persistent Shell

Every screen in the application shares a deterministic spatial shell (`1600x1000` reference desktop/VR canvas):

1. **Far-Left M3 Navigation Rail (`88px` width, persistent):**
   * **Top Cluster:** *Virtual Camera* master toggle (PipeWire/DMA-BUF stream active in Secondary Green `#859900`) + *Supporting Inspector* expand/collapse button.
   * **Center Destinations (6 primary views):**
     1. `Live` (*Live Studio Director*)
     2. `Avatar` (*4 sub-views*)
     3. `Face` (*3 sub-views*)
     4. `Ambiance` (*3 sub-views*)
     5. `Props & FX` (*2 sub-views*)
     6. `System` (*Full-screen TUI & Linux/OSC Telemetry*)
   * **Bottom Anchor:** Instant *Solarized Dark (`#002b36`) $\leftrightarrow$ Solarized Light (`#fdf6e3`)* theme toggle.
2. **Safe-Stream Staging Architecture (All views except `Live`):**
   * Edits operate in an isolated **Sandbox / Staged State** (`DraftState` struct in Rust) cloned from the active `LiveState`.
   * A bottom-center **Staging Commit Floating Bar** (`Discard` vs `Apply to Live Stream` atomic swap over IPC) pairs with a bottom-right **Picture-in-Picture (PiP) Live Monitor** displaying the uninterrupted on-air `DMA-BUF` texture.

---

## 3. Design System Reference Sheets (Google Stitch Foundations)

| Sheet ID | Title | Scope & Validated Components |
|---|---|---|
| **Sheet 01** | `ds-01-atoms-molecules` | Variable Material Symbols Rounded, Alpha Checkerboard decorator, VRM Thumbnails, `56px` M3 Expressive Pill/Squircle Decorator Buttons, Exclusive Connected Button Groups, 3-style Custom Segmented Chips (hairline / dot / split-cut), Unambiguous Switches, VR Thick Sliders (Horizontal `±`, Vertical `±`, 5-step Notched Icon Slider). |
| **Sheet 02** | `ds-02-spatial-3d-cielab` | 3D Translation/Scale/Rotation Gizmos (`XYZ` Solarized Red/Green/Blue), VRM Bone Armature chains, Orbital XY 3D Direction Sphere, 3D Avatar Pedestal Turntable Preview, Perceptual CIELAB Radial Color Picker (outer `L*` scroll ring + inner `a*b*` plane). |
| **Sheet 03** | `ds-03-staging-curves-tui` | M3 Navigation Rail, Floating Toolbars, Safe-Stream Staging Commit Bar, Free-Ratio VRM Crop Viewport + Draggable Live PiP Monitor, M3 Spring / Unity Speed Curve Editor, Kitty-compatible CLI/TUI Log Terminal embed. |

---

## 4. Complete Application Sitemap (14 Screens Across 6 Destinations)

### Destination 1 — `Live Studio` (Real-Time Broadcast Director)
* **`screen-01-live-studio` — Direct On-Air Stage & Director HUD**
  * **Left Supporting Inspector (`320px`, collapsible):** *Camera Presets* (`2x2` grid: Bust, Close-Up, Full Body, Desk), *Active Props* quick toggles, *Instant FX Soundboard* (`2x2` Magenta trigger pads).
  * **Center Stage:** Full Alpha Checkerboard with real-time VRM Crop Frame (Cyan corner brackets).
  * **4 Floating HUD Overlays:**
    1. *Top-Left Unified 2-Segment Environment Pod:* Orbital Wind Sphere + Orbital Key Light Sphere | Compact CIELAB Radial Picker + `Auto (Screen)` monitor-sync switch.
    2. *Top-Right Telemetry Segmented Chip:* `[● ACTIVE] | [120 FPS] | [Expression] | [DMA-BUF] | [OSC: 64]`.
    3. *Right-Edge Camera Floating Toolbar:* `Persp/Ortho` toggle + Camera Orbit Sphere + Vertical Zoom Slider (`±`).
    4. *Bottom-Center Aspect Ratio Floating Toolbar:* 5-stop Discrete Notched Slider (`21:9`, `16:9`, `4:3`, `1:1`, `9:16`).

---

### Destination 2 — `Avatar` (Model, Skeleton & Secondary Physics)
Sub-navigation via top 4-segment Exclusive Connected Button Group:

* **`screen-02-avatar-library` — VRM Models & Pedestal Preview**
  * **Inspector:** `Import .VRM Model` CTA, `VRM 1.0 / 0.x` filter chips, 2-column Avatar Thumbnail Grid with version badges.
  * **Right Stage:** Full-body VRM on graduated 3D Turntable Pedestal + Camera Toolbar + Staging Commit Bar + Live PiP Monitor.
* **`screen-03-avatar-osc-kalman` — OSC Tracking, Kalman Smoothing & X-Ray Debug**
  * **Inspector:** OSC status/bitrate (`:9000`, `pkt/s`, `kbps`, jitter), Connected Tracking Sources (*Babble, SteamVR/Monado, MediaPipe*), Channel switches (*Body, Hands, Face*), VR Thick Sliders for **Kalman Smoothing** per group.
  * **Right Stage:** Zoomed translucent avatar with **X-Ray VRM Armature Skeleton Overlay** + live blendshape weight micro-bars + layer filter chip + Live PiP Monitor.
* **`screen-04-avatar-bone-offsets` — 3D Bone Rotation Offsets & Mirror Symmetry**
  * **Inspector:** `Mirror Symmetry (L ↔ R)` switch, Rotation/Translation gizmo mode chip, humanoid bone picker, `Base + Offset` Euler monospace formula readout, X/Y/Z offset thick sliders (`±`), `Reset Selected Bone` & `Reset All Offsets`.
  * **Right Stage:** Interactive 3D Spherical Rotation Gizmo on selected joint node with angular offset wedge and Magenta mirrored joint highlight + Staging Bar + Live PiP.
* **`screen-05-avatar-spring-bones` — Dynamic SpringBone Physics Groups**
  * **Inspector:** Dynamic bone group selector (`+ Add Group`: Hair, Ears, Cape) + VR Thick Sliders for **Stiffness (Raideur)**, **Damping (Amortissement)**, **Gravity**, and **Affected by Studio Wind** switch.
  * **Right Stage:** Articulated Cyan SpringBone capsules + Magenta VRM Collider Spheres + `Trigger Test Gust / Shake` pill + Staging Bar + Live PiP.

---

### Destination 3 — `Face` (Camera Mesh, Thresholds, Gaze & Expression Kinetics)
Sub-navigation via top 3-segment Exclusive Connected Button Group:

* **`screen-06-face-camera-thresholds` — Camera Mesh Debug, Neutral Calibration & Ghost Thresholds**
  * **Inspector:** `Calibrate Neutral Pose` CTA + Global Sensitivity slider; **Unified Expression Detect & Edit Grid** (Green live detection dot + Cyan active edit border); **Ghost-Threshold Comparator Sliders** (`≥` / `≤` operator button + live translucent Cyan ghost bar + draggable Magenta trigger thumb `±`); `Disable Blinking During This Expression` switch.
  * **Right Stage:** Camera Source selector toolbar + **16:9 Live Webcam Feed with 3D Triangulated Wireframe Face Mesh & Pupil Vectors** + Staging Bar + Live PiP.
* **`screen-07-face-eyes-blink` — Eye Gaze, Auto-Blink & VRM Blendshapes**
  * **Inspector:** Eye Gaze mode (`Camera`, `Cursor`, `Micro-Saccades`) & pupil clamp; `Automatic Natural Blink` switch + interval/speed sliders + independent wink lock; VRM Blendshape clamp sliders (`BlinkLeft`, `BlinkRight`, `LookUp/Down`) with live ghost bars.
  * **Right Stage:** **Close-Up 3D Staged Avatar Face Preview** (replaces webcam) with draggable 3D Cyan eye-convergence target reticle + Camera Toolbar + Staging Bar + Live PiP.
* **`screen-08-face-transitions-spring` — Dynamic Expression Transitions & Spring Curve**
  * **Inspector:** Unified Expression target selector; Composition Connected Button Group (`Additive (+)` | `Multiplicative (×)` | `Exclusive`); Global Mixer Sensitivity slider; **2D Spring & Speed Acceleration Curve Editor** (overshoot trajectory, VR tangent handles, Attack Stiffness & Release Damping sliders).
  * **Right Stage:** Close-Up 3D Staged Avatar Face playing `Test Transition Loop` morph preview + Camera Toolbar + Staging Bar + Live PiP.

---

### Destination 4 — `Ambiance` (Wind Sandbox, CIELAB Lighting & MToon Shader)
Sub-navigation via top 3-segment Exclusive Connected Button Group:

* **`screen-09-ambiance-wind` — Studio Wind, Turbulence & Gust Sandbox**
  * **Inspector:** Sandbox notice banner; `Enable Studio Wind` switch + 3D Orbital Wind Direction Sphere; Base Wind Strength & Turbulence sliders; `Periodic Wind Gusts` switch + Gust Peak Intensity & Interval sliders.
  * **Right Stage:** 3D Avatar with animated 3D airflow streamlines + `Fire Manual Gust Impulse` pill + Camera Toolbar + Staging Bar + Live PiP.
* **`screen-10-ambiance-cielab-lighting` — Dynamic CIELAB Lighting & Scene Intensity**
  * **Inspector:** Color Source Connected Button Group (`Fixed CIELAB Color` vs `Auto Screen Dominant`); **Perceptual CIELAB Radial Picker** (`a*b*` disc + outer rotary `L*` ring) paired with **3D Light Direction Orbital Sphere**; independent **Scene Illumination Strength** sliders (*Main Key Light Strength* & *Ambient Fill Power*).
  * **Right Stage:** 3D Avatar lit by staged CIELAB light + 3D incoming light-ray angle gizmo + Staging Bar + Live PiP.
* **`screen-11-ambiance-mtoon-shader` — MToon Shader, Sharp Rim Tip, Shadows & Emission**
  * **Inspector:** Shader pipeline chip (`MToon 1.0`, `LilToon Style`, `Unlit`) + 4 visual presets; Toon Shadows (*Shade Toony* sharpness, *Shade Shift*, shadow tint); **Rim Contour & Fine Tip** (*Rim Intensity*, *Fine Tip Sharpness / Fresnel Power & Lift*, *Outline Width*); *Emissive Glow Multiplier* HDR slider.
  * **Right Stage:** Zoomed 3D Upper-Body Avatar highlighting cel-shading cuts and razor-thin grazing Rim Light tips + `[Full Render | Isolate Rim | Isolate Shadow]` chip + Staging Bar + Live PiP.

---

### Destination 5 — `Props & FX` (3D Accessories & Expressive Particle Engine)
Sub-navigation via top 2-segment Exclusive Connected Button Group:

* **`screen-12-props-anchors` — 3D Props Library, VRM Bone Attachment & Move/Scale**
  * **Inspector:** `+ Import .GLB / Prop` CTA + 2x2 Prop Thumbnail Grid; Bone Attachment selector (`RightHand`, `Head`, `Chest`, or `World Space`) + physics lag switch; Gizmo Mode group + **Uniform Prop Scale** thick slider (`±`) & XYZ offset pills.
  * **Right Stage:** 3D Avatar wearing prop on highlighted Magenta bone socket with **Combined 3D Move + Scale Gizmo** (XYZ arrows, scale cubes, central uniform scale sphere) + Staging Bar + Live PiP.
* **`screen-13-particle-fx-creator` — Compact Unity-Style Particle FX Synthesizer**
  * **Inspector:** Preset pills (*Soap Bubbles, Confetti, Star Aura*) + bone/world anchor; **Module 1 (Emission & Lifetime):** `Continuous Loop` vs `One-Shot Burst`, Cone/Sphere/Box shape, Rate/Density & Lifetime (`±jitter`) sliders; **Module 2 (Motion & Forces):** Base Start Speed, Gravity/Buoyancy (`-g` to `+g`), Orbital Direction Sphere for *Force Over Time* + Air Drag; **Module 3 (Color & Size Over Time):** `[Fixed | Over Time A→B | Random]` CIELAB gradient swatches + compact *Size Over Time* Bezier/Spring curve.
  * **Right Stage:** 3D Avatar with glowing wireframe emitter volume gizmo spawning live particles + `▶ Test Burst / Replay` pill + particle counter + Staging Bar + Live PiP.

---

### Destination 6 — `System` (Linux Media Telemetry, OSC Ports & Full-Screen TUI)

* **`screen-14-system-telemetry-tui` — PipeWire/DMA-BUF Inspector & Full-Screen Kitty TUI Terminal**
  * **Architectural Rule:** **Zero 3D viewport** on the right workspace; 100% of the right pane is dedicated to the full-screen TUI/CLI Log Terminal (with only the floating Live PiP Monitor in the bottom-right corner).
  * **Left System Inspector (`440px`):**
    1. *Frame Time & Linux Media Stack:* Real-time CPU/GPU Frame Time sparkline (`ms`), Target FPS cap (`60 / 90 / 120 Hz`), health badges for **PipeWire** node/quantum, **DMA-BUF** zero-copy DRM FourCC shared FD, and **IPC** Unix socket latency.
    2. *Network Ports & OSC Throughput:* Active **Transmitted OSC Parameters** counter (`68 / 256` @ `90 Hz`) + editable UDP/WS port fields (`OSC In :9000`, `OSC Out :9001`, `IPC/WS :7842`).
    3. *Global VRM Runtime Safeguards:* VRAM/Texture cap (`Native / 2K / 4K`), `Auto-Normalize VRM T-Pose on Import` switch, `Strict VRM 1.0 License Check` switch, and `Purge Shader Cache` button.
  * **Right Full-Screen Kitty/TUI Terminal (`Base03 #002b36`, `Recursive Mono`):**
    * *Header Bar:* Regex search input + Segmented Log Level Chips (`ALL, TRACE, DEBUG, INFO, WARN, ERROR`) + `Copy Selected`, `Copy All`, and privacy-scrubbed `Export to Pastebin` (`Scrub IPs & Paths`) buttons.
    * *Terminal Body:* Pinned Unicode rounded TUI telemetry box (`╭───╮` with braille/block meters) above selectable, color-coded Solarized ANSI trace lines + bottom Staging Commit Bar (for safe port rebinding) + bottom-right Live PiP Monitor.

---

## 5. Rust UI Implementation Notes (Stitch $\rightarrow$ Native Code)

When translating Google Stitch HTML/Figma outputs into Rust:
1. **State Separation (`LiveState` vs `StagedState`):** Keep an `Arc<RwLock<SceneConfig>>` or lock-free triple-buffer (`triple_buffer` crate) for the real-time render thread; inspector widgets mutate a UI-owned `StagedConfig` clone and compute a dirty diff flag to automatically surface the **Staging Commit Bar**.
2. **Custom Widget Shaders (`WGSL`):** Implement the **CIELAB Radial Picker** (true `Oklab`/`CIELAB` gamut clipping in fragment shader), **Alpha Checkerboard**, **Spring Curve Graph**, and **Ghost-Threshold Slider** as single-pass rounded SDF `WGSL` quads (`iced::shader`, `egui::PaintCallback`, or custom `vello`/`wgpu` UI pass) for crisp 120Hz VR rendering at any DPI.
3. **Unified Log Sink (`tracing` $\rightarrow$ TUI & GUI):** Subscribe a ring-buffer layer to Rust's `tracing` crate that formats spans both to stdout (`kitty` truecolor / 16-color Solarized TUI via `ratatui`) and directly to the GUI's `screen-14` virtualized log list, guaranteeing 1:1 visual parity between CLI and GUI modes.