# Visual UI Inspection Protocol (`vstrem storybook`)

> **Mandatory for every UI, layout, token, shader, or painter change** before committing or pushing. Never rely solely on unit tests or `taffy` bounds — always render and visually inspect the actual `egui-wgpu` PNG output.

---

## 1. Render Headless PNG Snapshots

Render all Storybook stories (or a filtered subset) to PNG images using the headless `egui-wgpu` pipeline:

```bash
# Render all 12 Storybook stories (Solarized Dark, fr-FR, X-Ray 56px enabled)
mise exec -- task storybook:snapshots

# Render to a scratch directory (keeps git working tree clean)
mise exec -- task storybook:snapshots OUT=/tmp/vstrem-snaps

# Filter by chapter or story id, and override theme / locale
mise exec -- task storybook:snapshots OUT=/tmp/vstrem-snaps -- --filter atoms
mise exec -- task storybook:snapshots OUT=/tmp/vstrem-snaps -- --filter pages --theme light --lang en
```

- Snapshots are written as `<chapter>_<story>.png` at `1440x900` logical resolution with the **Knobs & X-Ray** inspector and `56px` VR hit-target boxes visible.
- Put temporary inspection PNGs in `/tmp/...` or the conversation scratch directory (or `target/storybook-snapshots`, which is gitignored) — never commit ad-hoc snapshot dumps.

---

## 2. Inspect Every Rendered PNG Visually

Open the generated PNGs with `read_file` (multimodal vision) and verify **all** of the following:

1. **Zero X-Ray Errors**: Header must report `X-Ray: 8/16/24px | min 56px | err=0` with no red error outlines.
2. **Zero Text Clipping or Overlap**: Every label, monospace badge (`120 FPS`, `99+`), chip, and caption fits comfortably inside its container without truncation or colliding with adjacent widgets.
3. **M3 Expressive Fidelity**: Compare against the scraped references in [`.agents/design-ref/m3-expressive/`](../design-ref/m3-expressive/README.md) and [`.agents/design-ref/stitch_vr_vtuber_ui_kit/`](../design-ref/stitch_vr_vtuber_ui_kit/):
   - **Buttons**: pill (`9999px`) resting -> `14px` squircle on press, crisp Material Symbol leading icon, `2px` Cyan halo on `VrFocused`.
   - **Connected Button Groups**: `3px` gaps, outer `28px` / inner `8px` corners, selected segment morphed to full pill with `✓`.
   - **Badges**: `8px` small dot or `16px` count pill anchored top-right on icon destinations with surface cutout ring.
   - **Chips**: `8px` radius `36px` visual pill (`Filter` `✓` + tonal fill, `Input` trailing `×`, `Assist` outlined) inside `56px` VR hit targets.
4. **Solarized Dark & Light Contrast**: Re-render with `--theme light --lang en` when modifying colors, shaders, or long copy to confirm WCAG AA contrast and zero overflow across locales.

---

## 3. Interactive Live Inspection & Headless Matrix Audit

- **Interactive Explorer** (test hover, click, drag, scroll-wheel, live Dark/Light & FR/EN toggles):
  ```bash
  mise exec -- task storybook -- --filter organisms/spatial-and-color --xray
  ```
- **Headless 192-Case Matrix Audit** (all stories × 4 presets × Dark/Light × FR/EN):
  ```bash
  mise exec -- task storybook:verify
  ```
- **Full Workspace Quality Gate**:
  ```bash
  mise exec -- task check
  ```
