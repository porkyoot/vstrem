# Project Fluent localization catalog for vstrem (English - United States)
# DESIGN.md rule: zero multi-word ALL CAPS labels, zero ON/OFF inside switches.

view-direct-camera = Direct & Camera
view-avatar-tracking = Avatar & Tracking
view-face-expressions = Face & Expressions
view-ambiance = Ambiance
view-system-logs = System & Logs

action-load-vrm = Load VRM Avatar
action-toggle-vr-comfort = VR Comfort Mode

status-pipewire-live = PipeWire Stream Live
status-osc-receiving = OSC Receiver Active
status-avatar-loaded = VRM Avatar Loaded
status-avatar-load-failed = VRM Load Failed

nav-live = Live
nav-avatar = Avatar
nav-face = Face
nav-ambiance = Ambiance
nav-props-fx = Props & FX
nav-system = System

shell-virtual-camera = Virtual Camera
shell-inspector-collapse = Collapse Inspector
shell-theme-toggle = Solarized Theme

staging-discard-draft = Discard Draft
staging-commit-to-live = Apply to Live Stream
staging-pending-label = Pending Draft Changes

pip-live-badge = Live Stream
pip-live-fps-badge = LIVE · { $fps } FPS
pip-fps-label = Frames per second

slider-decrement = Decrease value
slider-increment = Increase value
slider-value-role = Adjustment slider

comparator-greater-equal = Greater or equal
comparator-less-equal = Less or equal

expression-live-detected = Live expression detected
expression-edit-target = Active edit target

orbital-azimuth-label = Azimuth
orbital-elevation-label = Elevation
orbital-sphere-role = Orbital direction sphere

color-picker-luminance-ring = Luminance ring L*
color-picker-chromatic-disc = Chromatic disc a*b*
color-picker-swatch-live = Live color
color-picker-swatch-staged = Staged color

spring-curve-graph-role = Spring curve editor
spring-curve-stiffness = Spring stiffness
spring-curve-damping = Spring damping

toolbar-floating-role = Floating toolbar
inspector-card-role = Tonal inspector card

atom-button-role = Action button
atom-switch-role = Toggle switch
atom-thumbnail-role = Media thumbnail
atom-badge-role = Telemetry badge
segmented-group-role = Segmented selector group

storybook-title = vstrem Storybook Explorer
storybook-chapter-foundations = 00 — Foundations & Tokens
storybook-chapter-atoms = 01 — Atoms
storybook-chapter-molecules = 02 — Molecules
storybook-chapter-organisms = 03 — Organisms
storybook-chapter-pages = 04 — Pages Sandbox
storybook-preset-clean-idle = Clean Idle
storybook-preset-staged-drafts = Live with Staged Drafts
storybook-preset-osc-wave = OSC Calibration Wave
storybook-preset-warning-overload = Warning Overload
storybook-inspector-knobs = Knobs & X-Ray Inspector
storybook-xray-toggle = X-Ray 56px Layout
storybook-force-state = Force Interaction State
storybook-state-auto = Auto
storybook-state-resting = Resting
storybook-state-hovered = Hovered
storybook-state-vr-focused = VR Focus
storybook-state-pressed = Pressed
storybook-state-disabled = Disabled
storybook-event-log = UI Event Log
storybook-pages-placeholder = Sandbox ready for Batches A, B and C
storybook-locale-toggle = Interface Language
storybook-simulate-edit = Simulate +1 edit
storybook-mode-interactive = Mode: Interactive
storybook-mode-forced = Mode: Forced State
storybook-live-wave-toggle = Live Wave

stage-viewport-role = Primary 3D stage viewport
stage-overlay-direct = Direct on-air 3D stage
stage-overlay-pedestal = 3D turntable pedestal
stage-overlay-xray-skeleton = X-Ray VRM armature skeleton
stage-overlay-bone-gizmo = 3D spherical bone gizmo
stage-overlay-spring-capsules = SpringBone capsules & colliders

screen-live-studio = Live Studio
live-camera-presets-title = Camera Presets
live-preset-bust = Bust
live-preset-close-up = Close-Up
live-preset-full-body = Full Body
live-preset-desk = Desk
live-active-props-title = Active Props
live-prop-headphones = Headphones
live-prop-mic = Desk Mic
live-prop-glasses = Glasses
live-instant-fx-title = Instant FX
live-fx-confetti = Confetti
live-fx-sparkles = Sparkles
live-fx-spotlight = Spotlight
live-fx-hearts = Hearts
live-auto-screen-sync = Auto (Screen)
live-camera-projection = Persp / Ortho
live-camera-zoom = Camera Zoom
live-aspect-ratio = Aspect Ratio
ratio-21x9 = 21:9
ratio-16x9 = 16:9
ratio-4x3 = 4:3
ratio-1x1 = 1:1
ratio-9x16 = 9:16

avatar-tab-library = Library
avatar-tab-osc-kalman = OSC & Kalman
avatar-tab-bone-offsets = Bone Offsets
avatar-tab-spring-bones = SpringBones

avatar-import-vrm = Import .VRM Model
avatar-filter-vrm10 = VRM 1.0
avatar-filter-vrm0x = VRM 0.x
avatar-turntable-speed-05x = 0.5x
avatar-turntable-speed-10x = 1.0x
avatar-turntable-play-pause = Turntable Play / Pause

osc-status-title = OSC Stream
osc-source-babble = Babble
osc-source-monado = SteamVR / Monado
osc-source-mediapipe = MediaPipe
osc-channel-body = Body
osc-channel-hands = Hands
osc-channel-face = Face
kalman-smoothing-title = Kalman Smoothing
xray-layer-filter = X-Ray Layer
blendshape-monitor-title = Live Blendshapes

bone-mirror-symmetry = Mirror Symmetry (L ↔ R)
bone-gizmo-mode-rotate = Rotation
bone-gizmo-mode-translate = Translation
bone-selector-title = Humanoid Bone
bone-offset-readout = Base { $base }° + { $delta }°
bone-offset-x = Offset X
bone-offset-y = Offset Y
bone-offset-z = Offset Z
bone-reset-selected = Reset Selected Bone
bone-reset-all = Reset All Offsets

spring-add-group = Add Group
spring-group-hair = Hair
spring-group-ears = Ears
spring-group-cape = Cape
spring-stiffness = Stiffness
spring-damping = Damping
spring-gravity = Gravity
spring-affected-by-wind = Affected by Studio Wind
spring-trigger-test-gust = Trigger Test Gust / Shake


# Batch B — Stage Overlays (screens 06..11)
stage-overlay-face-mesh = 16:9 Live Face Mesh
stage-overlay-face-gaze = Close-Up Gaze Reticle
stage-overlay-face-spring = Transition Loop Preview
stage-overlay-wind-stream = 3D Airflow Streamlines
stage-overlay-light-ray = 3D CIELAB Light Ray
stage-overlay-mtoon-rim = MToon Rim & Shadow Preview

# Destination 3 — Face (screens 06..08)
face-tab-camera-thresholds = Camera
face-tab-eyes-blink = Eyes
face-tab-transitions-spring = Spring

face-calibrate-neutral = Calibrate Neutral
face-global-sensitivity = Global Sensitivity
face-expr-joy = Joy
face-expr-surprised = Surprised
face-expr-angry = Angry
face-expr-smirk = Smirk
face-rule-brow-inner-up = Brow Inner Up
face-rule-jaw-open = Jaw Open
face-disable-blink-expr = Disable Blinking During Expression
face-camera-source-webcam = Webcam
face-camera-source-vmc = VMC/OSC

face-gaze-camera = Camera
face-gaze-cursor = Cursor
face-gaze-micro-saccades = Saccades
face-pupil-clamp = Pupil Clamp
face-auto-natural-blink = Automatic Natural Blink
face-blink-interval = Blink Interval
face-blink-speed = Blink Speed
face-independent-wink-lock = Independent Wink Lock
face-clamp-blink-left = VRM BlinkLeft
face-clamp-blink-right = VRM BlinkRight
face-clamp-look-up-down = VRM LookUp / Down

face-blend-additive = Add (+)
face-blend-multiplicative = Mult (×)
face-blend-exclusive = Exclusive
face-mixer-sensitivity = Mixer Sensitivity
face-attack-stiffness = Attack Stiffness
face-release-damping = Release Damping
face-test-transition-loop = Test Loop

# Destination 4 — Ambiance (screens 09..11)
ambiance-tab-wind = Wind
ambiance-tab-cielab-lighting = CIELAB
ambiance-tab-mtoon-shader = MToon

wind-sandbox-banner = Sandbox
wind-enable-studio = Enable Studio Wind
wind-base-strength = Base Wind Strength
wind-turbulence = Turbulence
wind-periodic-gusts = Periodic Wind Gusts
wind-gust-peak = Gust Peak Intensity
wind-gust-interval = Gust Interval
wind-fire-manual-gust = Manual Gust

light-source-fixed-cielab = CIELAB
light-source-auto-screen = Screen
light-main-key-strength = Main Key Light Strength
light-ambient-fill-power = Ambient Fill Power

shader-pipeline-mtoon1 = MToon
shader-pipeline-liltoon = LilToon
shader-pipeline-unlit = Unlit
shader-preset-anime-cel = Anime Cel
shader-preset-soft-pastel = Soft Pastel
shader-preset-back-rim = Back Rim
shader-preset-night-glow = Night Glow
shader-card-toon-shadows = Toon Shadows
shader-shade-toony = Shade Toony
shader-shade-shift = Shade Shift
shader-card-rim-tip = Rim Contour & Fine Tip
shader-rim-intensity = Rim Intensity
shader-rim-fresnel = Fine Tip Fresnel
shader-rim-lift = Rim Lift
shader-outline-width = Outline Width
shader-emissive-glow = Emissive Glow (HDR)
shader-view-full-render = Full
shader-view-isolate-rim = Rim
shader-view-isolate-shadow = Shadow


# Destination 5 — Props & FX (screens 12..13)
props-stage-overlay-gizmo = Move + Scale Bone Gizmo
fx-stage-overlay-emitter = Wireframe Emitter Volume
props-tab-anchors = Props & Anchors
props-tab-particle-fx = Particle FX
props-import-glb = + Import .GLB / Prop
props-thumb-glasses = Solarized Glasses
props-thumb-headphones = Studio Headphones
props-thumb-mic = Boom Mic
props-thumb-plushie = Desk Plushie
props-anchor-right-hand = RightHand
props-anchor-head = Head
props-anchor-chest = Chest
props-anchor-world-space = World Space
props-physics-lag = Physics Lag / Inertia
props-gizmo-move = Move
props-gizmo-scale = Scale
props-gizmo-move-scale = Move+Scale
props-uniform-scale = Uniform Prop Scale
props-offset-x = Offset X
props-offset-y = Offset Y
props-offset-z = Offset Z

fx-preset-soap-bubbles = Soap Bubbles
fx-preset-confetti = Confetti
fx-preset-star-aura = Star Aura
fx-card-emission = Module 1 — Emission & Lifetime
fx-mode-continuous = Continuous Loop
fx-mode-one-shot = One-Shot Burst
fx-shape-cone = Cone
fx-shape-sphere = Sphere
fx-shape-box = Box
fx-emission-rate = Rate / Density
fx-lifetime = Lifetime (s)
fx-lifetime-jitter = Lifetime Jitter
fx-card-motion = Module 2 — Motion & Forces
fx-start-speed = Start Speed
fx-gravity-buoyancy = Gravity / Buoyancy
fx-orbital-force = Force Over Time
fx-air-drag = Air Drag
fx-card-appearance = Module 3 — Color & Size Over Time
fx-color-fixed = Fixed
fx-color-over-time = Over Time A → B
fx-color-random = Random
fx-size-over-time = Size Over Time
fx-test-burst-replay = Test Burst / Replay
fx-active-count = Active Particles

# Destination 6 — System & Kitty TUI (screen 14)
sys-inspector-title = System & Linux Media
sys-card-frame-media = Frame Time & Media Stack
sys-card-network-osc = Network Ports & OSC
sys-card-vrm-safeguards = Global VRM Safeguards
sys-cpu-gpu-frame-time = CPU/GPU Frame Time
sys-target-fps-cap = Target FPS Cap
sys-fps-60 = 60 Hz
sys-fps-90 = 90 Hz
sys-fps-120 = 120 Hz
sys-health-pipewire = PipeWire
sys-health-dma-buf = DMA-BUF Zero-Copy
sys-health-ipc-latency = IPC Latency
sys-osc-active-params = OSC Params
sys-port-osc-in = OSC In
sys-port-osc-out = OSC Out
sys-port-ipc-ws = IPC/WS
sys-vram-cap-label = VRAM / Textures Cap
sys-vram-native = Native
sys-vram-2k = 2K
sys-vram-4k = 4K
sys-safeguard-tpose = Auto-Normalize VRM T-Pose
sys-safeguard-license = Strict VRM 1.0 License Check
sys-purge-shader-cache = Purge Shader Cache
sys-tui-terminal-role = Kitty-Compatible TUI Terminal
sys-tui-search-placeholder = Regex Filter
sys-tui-level-all = ALL
sys-tui-level-trace = TRACE
sys-tui-level-debug = DEBUG
sys-tui-level-info = INFO
sys-tui-level-warn = WARN
sys-tui-level-error = ERROR
sys-tui-copy-selected = Copy Selected
sys-tui-copy-all = Copy All
sys-tui-export-scrubbed = Export (Scrub IPs & Paths)
