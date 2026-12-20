# Issue 205d2 — Phase 2.5-D2: CIELAB Rounded Caps, Crisp Gamut & 80x80 Twin Live Pods

- **Milestone**: E2 — Interface Graphique Solarized M3E & Safe-Stream Staging
- **Status**: `DONE`
- **Owner**: Phase 2.5-D2
- **References**:
  - `.agents/adr/0005-atomic-design-strict-layout-and-wcag.md`
  - `.agents/adr/0007-algebraic-testing-and-honest-mutants.md`
  - `.agents/design-ref/DESIGN.md`
  - `.agents/design-ref/SITE.md`
  - `.agents/guides/visual-ui-inspection.md`

## Scope & Technical Specifications

1. **Rounded Semicircular Caps on `L*` Luminance Ring (`wgsl/sdf_primitives.wgsl` & `cielab_geom.rs`)**:
   - Replace the flat angular cut at the bottom of the `L*` arc (`270°`, `theta_start = 45°`, `theta_end = 315°`, centered opening at bottom) with an arched capsule SDF:
     - Inside `[\theta_start, \theta_end]`: `d = abs(length(p) - R_mid) - w`.
     - Outside in the bottom gap: `d = min(length(p - E_start), length(p - E_end)) - w`.
   - Clamp luminance progression `t = clamp((deg - theta_start) / (theta_end - theta_start), 0.0, 1.0)` with zero `atan2` discontinuity across caps so the left cap is `L* = 0` and the right cap is `L* = 100`.
   - Place the `L*` cursor strictly on `R_mid` between `theta_start` and `theta_end`.

2. **Inner `a*b*` Disc: Zero Gray Halo & Strict Magenta Confinement (`wgsl/sdf_primitives.wgsl`)**:
   - Extend chromatic coordinates to `(a*, b*) in [-128.0, +128.0]^2` and multiply both `in_gamut` and final alpha by the inner guide circle SDF mask (`d_inner = length(p) - r_inner`).
   - Compute signed linear sRGB gamut margin `m = min(min(r, 1 - r), min(min(g, 1 - g), min(b, 1 - b)))` and screen-space derivative `fw = max(fwidth(m), 1e-4)` in uniform control flow for a razor-sharp `1px` anti-aliased gamut border over `#04313d` (`surface_container_low`) with a `1px` `#586e75` (`outline_variant`) hairline at `m ≈ 0`.

3. **Twin `80x80px` Variants (`Compact` CIELAB + `Mini` Orbital Sphere) & `Live Studio` Top-Left Pod**:
   - Add `CielabPickerVariant::{Full, Compact}` and `OrbitalSphereVariant::{Full, Mini}` in `vstrem-ui-layout` (exact `80x80dp` square box, `>= 56x56dp` VR hit target).
   - `Compact` CIELAB (`80x80`): no comparison swatch, no `L* a* b* #HEX` pills, `~9px` `L*` ring with rounded caps and `11px` cursor, proportional `a*b*` disc with `8px` reticle, direct drag & scroll-wheel.
   - `Mini` Orbital Sphere (`80x80`): no `Az / El` pills, identical external diameter to the `Compact` CIELAB ring, crisp equator/meridian & Cyan vector pin, optional subtle corner icon (`Wind` / `Light`) strictly inside `80x80`.
   - Key SDF uniforms per `WidgetId` in `SdfRenderResources` (ADR-0005) so multiple spheres and pickers render independently in the same frame.
   - Compose `screen-01-live-studio` Top-Left Environment Pod as a compact horizontal `#134b5b` bar (`padding: 12px 16px`, `align_items: Center`, `gap: 12px`): `[Mini Wind 80x80]` + `[Mini Key Light 80x80]` + `1px #586e75` divider + `[Compact CIELAB 80x80]` + `[Auto (Screen) UnambiguousSwitch]`.
   - Showcase `Full` and twin `Compact / Mini (80x80px)` side-by-side in Storybook `03 — Organisms`.

## Verification Criteria

- [x] Headless PNG snapshots of `03 — Organisms` and `screen-01-live-studio` visually inspected (rounded caps, zero gray halo, zero Magenta bleed, exact `80x80` twin alignment).
- [x] `mise exec -- task storybook:verify` passes with 0 violations.
- [x] `mise exec -- task check` (`fmt`, `lint`, `audit`, `test`) passes cleanly.
- [x] `cargo mutants` on touched pure crates reports 0 surviving mutants.
