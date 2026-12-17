# Material Design 3 Expressive — Scraped Reference & 35-Shape Catalog

> **Read-Only Design Reference** scraped via Playwright from `https://m3.material.io/components` and `https://m3.material.io/styles/shape/overview-principles`, plus the official Apache-2.0 AndroidX `MaterialShapes.kt` specification.
> Remember the `vstrem` truth hierarchy: `DESIGN.md` > `SITE.md` > `tokens/*.toml` > Reference Screenshots.

## 1. Playwright Screenshots (`screenshots/`)

| Slug | Source URL | Screenshot |
| :--- | :--- | :--- |
| `components-overview` | `https://m3.material.io/components` | `screenshots/components-overview.png` |
| `buttons-overview` | `https://m3.material.io/components/buttons/overview` | `screenshots/buttons-overview.png` |
| `buttons-specs` | `https://m3.material.io/components/buttons/specs` | `screenshots/buttons-specs.png` |
| `button-groups-overview` | `https://m3.material.io/components/button-groups/overview` | `screenshots/button-groups-overview.png` |
| `icon-buttons-overview` | `https://m3.material.io/components/icon-buttons/overview` | `screenshots/icon-buttons-overview.png` |
| `badges-overview` | `https://m3.material.io/components/badges/overview` | `screenshots/badges-overview.png` |
| `badges-specs` | `https://m3.material.io/components/badges/specs` | `screenshots/badges-specs.png` |
| `switch-overview` | `https://m3.material.io/components/switch/overview` | `screenshots/switch-overview.png` |
| `sliders-overview` | `https://m3.material.io/components/sliders/overview` | `screenshots/sliders-overview.png` |
| `chips-overview` | `https://m3.material.io/components/chips/overview` | `screenshots/chips-overview.png` |
| `navigation-rail-overview` | `https://m3.material.io/components/navigation-rail/overview` | `screenshots/navigation-rail-overview.png` |
| `toolbars-overview` | `https://m3.material.io/components/toolbars/overview` | `screenshots/toolbars-overview.png` |
| `cards-overview` | `https://m3.material.io/components/cards/overview` | `screenshots/cards-overview.png` |
| `shape-overview` | `https://m3.material.io/styles/shape/overview-principles` | `screenshots/shape-overview.png` |
| `shape-morph` | `https://m3.material.io/styles/shape/shape-morph` | `screenshots/shape-morph.png` |

Full scraped JSON index (36 component links & headings): [`scraped-catalog.json`](./scraped-catalog.json).

---

## 2. M3 Expressive Atom Guidelines (Buttons & Badges)

### Expressive Buttons (`DecoratorButton`)
- **Emphasis Variants**: Primary Filled (`primary`), Secondary Tonal (`secondary_container`), Tertiary Expressive (`tertiary`), Outlined (`1px outline_variant` stroke, transparent/surface fill).
- **Shape & Morphing**: Full pill (`9999px`) resting shape -> `14px` squircle on `Pressed` (and optional `Selected` toggle state).
- **Leading Icon Decorator**: Crisp vector icon (`18–20px` optical box) with `8px` gap to label text, plus `2px` Solarized Cyan VR focus halo on `VrFocused`, and tonal hover state layer (`8%` tint).

### Expressive Badges (`TelemetryBadge`)
- **M3 Badge Anatomy**: Compact pill container (Large badge with status dot `●` + label + tabular monospace value pill, or Small `8px` unread/live indicator dot).
- **Color Roles**: Healthy/active status uses `secondary_container` / `secondary` dot; warning/alert uses `tertiary_container` / `error` dot; inactive uses `surface_container_high` / `on_surface_variant` — always WCAG AA `>= 4.5:1` text contrast.

---

## 3. Official 35 Material 3 Expressive Shapes (`MaterialShape`)

Derived from `androidx.compose.material3.MaterialShapes` (`RoundedPolygon` + `CornerRounding(radius, smoothing)` normalized to `[0, 1] x [0, 1]`). Upstream Kotlin sources, rendered 35-shape contact sheet, and full catalog table are stored in [`shapes/README.md`](./shapes/README.md).

1. `Circle` — 2. `Square` — 3. `Slanted` — 4. `Arch` — 5. `Fan` — 6. `Arrow` — 7. `SemiCircle`
8. `Oval` — 9. `Pill` — 10. `Triangle` — 11. `Diamond` — 12. `ClamShell` — 13. `Pentagon` — 14. `Gem`
15. `Sunny` — 16. `VerySunny` — 17. `Cookie4Sided` — 18. `Cookie6Sided` — 19. `Cookie7Sided` — 20. `Cookie9Sided` — 21. `Cookie12Sided`
22. `Ghostish` — 23. `Clover4Leaf` — 24. `Clover8Leaf` — 25. `Burst` — 26. `SoftBurst` — 27. `Boom` — 28. `SoftBoom`
29. `Flower` — 30. `Puffy` — 31. `PuffyDiamond` — 32. `PixelCircle` — 33. `PixelTriangle` — 34. `Bun` — 35. `Heart`

Implemented in Rust as `vstrem_ui_layout::MaterialShape` (pure 4-plane declarative shape decorator + normalized polygon generator) and rendered/cropped cleanly in `vstrem_adapters::ui_painter::shape_crop`.
