# Issue 205d1 — Phase 2.5-D1: Clipping Fixes, Exact Slider Anatomy & Rule-of-Thirds Grid

- **Milestone**: E2 — Interface Graphique Solarized M3E & Safe-Stream Staging
- **Status**: `DONE`
- **Owner**: Phase 2.5-D1
- **References**:
  - `.agents/adr/0002-parse-dont-validate-and-ieee754-casts.md`
  - `.agents/adr/0005-atomic-design-strict-layout-and-wcag.md`
  - `.agents/adr/0007-algebraic-testing-and-honest-mutants.md`
  - `.agents/guides/visual-ui-inspection.md`

## Scope & Mandatory Fixes

1. **Strict `taffy` Confinement & 2-Row Slider Anatomy** (`vstrem-ui-layout` + `slider_*.rs`):
   - `SliderMolecule` (`VrStepperHorizontal`, `GhostThresholdComparator`) decomposed as vertical `Column` (`gap: 8px`, total height `>= 86px`) with:
     - `HeaderRow` (`height: 22px`, `width: 100%`, `justify_content: SpaceBetween`, `align_items: Center`, `gap >= 12px` between label and `Recursive Mono` badge).
     - `ControlRow` (`height: 56px`, `width: 100%`, `Row`, `gap: 8px`, `align_items: Center`) containing `[Comparator 56x56 optional]` + `[- 56x56]` + `[Track flex_grow: 1, height: 28px]` + `[+ 56x56]`.
   - Storybook (`catalog_atoms.rs`) and inspector cards: single slider per row (`Column`) and effective `gap: 16px` (`friend_group`) between slider and following component.
   - Track extremes `0%` and `100%` (`slider_tracks.rs`): clean rounded caps (`14px` outer, `4px` inner cut against thumb at `track.right() - thumb_margin`), stop dot `4px` at `0%`.

2. **Exact Rounded Corner Masking** (`atom_media_painter.rs`, `shape_crop.rs`, `slider_ghost.rs`, `wgsl/sdf_primitives.wgsl`):
   - `RoundedMediaThumbnail`: alpha checkerboard masked by `sd_rounded_box` (`radius = 18px`), bottom metadata bar using `CornerRadii { nw: 0, ne: 0, se: 18, sw: 18 }` inset by `1px` inside `#586e75` border stroke drawn last.
   - `GhostThresholdComparator`: translucent Cyan live ghost bar (`35%` alpha) and Magenta trigger zone clipped analytically to the `28px` capsule (`r = 14px`) via semicircle height clamping `y_max(x) = sqrt(r^2 - (r - dx)^2)` for `dx < r`. Only the `36px` Magenta threshold needle intentionally extends above/below the `28px` track.

3. **Eliminate Double Border on `CustomSegmentedChip`** (`segmented_chip_painter.rs`):
   - `Hairline` (and `Dot`): each segment spans `100%` of chip height with exact asymmetric corners `(r, 0, 0, r)` / `(0, 0, 0, 0)` / `(0, r, r, 0)` where `r = height / 2`.
   - Active segment (`primary_container` + `1.5px` `#2aa198` stroke) aligns flush with outer chip border and hides immediately adjacent `1px` gray separators on both sides.

4. **Rule-of-Thirds 3x3 (9-Cell) Grid** (`live_pip_painter.rs` & `stage_guides_painter.rs`):
   - Replace `2x2` center cross in `LivePiPMonitorFrame` and `Live` stage framing guides with a 9-cell 3x3 grid: 2 vertical lines at `1/3 W`, `2/3 W`, 2 horizontal lines at `1/3 H`, `2/3 H`.
   - Thin `1px` `outline_variant` (~40% alpha), strictly clipped inside `20px` rounded mask over rounded-masked alpha checkerboard.

5. **Automated Clipping Audit & Verification**:
   - Add `assert_no_painted_primitive_escapes_layout_rect` test in painter integration tests (allowing only documented `VR Focus Halo` `3px + 2px` expansion).
   - Render & visually inspect PNG snapshots (`01 — Atoms`, `02 — Molecules`, `03 — Organisms`, `screen-03-avatar-osc-kalman`).
   - Run `task storybook:verify`, `task check`, and `cargo mutants` on touched pure crates (`0` surviving mutants).
