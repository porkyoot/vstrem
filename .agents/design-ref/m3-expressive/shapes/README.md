# Material Design 3 Expressive — 35 Official Shapes Reference

Upstream source: AndroidX `androidx.compose.material3.MaterialShapes` & `androidx.graphics.shapes.RoundedPolygon` (Apache-2.0).

## Stored Artifacts

- [`MaterialShapes.kt`](./MaterialShapes.kt) — Official AndroidX Kotlin definitions for all 35 Material 3 Expressive shapes.
- [`RoundedPolygon.kt`](./RoundedPolygon.kt) — Official AndroidX `RoundedPolygon` vertex-rounding and normalization geometry.
- [`atoms_material-shapes.png`](./atoms_material-shapes.png) — Rendered 7×5 contact sheet of all 35 shapes via `vstrem storybook --filter atoms`.
- Pure Rust implementation: [`crates/vstrem-ui-layout/src/shapes/`](../../../../crates/vstrem-ui-layout/src/shapes/mod.rs) (`MaterialShape`, `ShapeCropDecorator`, `sample_material_shape`, `shape_contains_point`).

## Complete 35-Shape Catalog

| # | `MaterialShape` Variant | Slug | Category |
| :---: | :--- | :--- | :--- |
| 1 | `Circle` | `circle` | Geometric |
| 2 | `Square` | `square` | Geometric |
| 3 | `Slanted` | `slanted` | Geometric |
| 4 | `Arch` | `arch` | Geometric |
| 5 | `Fan` | `fan` | Geometric |
| 6 | `Arrow` | `arrow` | Geometric |
| 7 | `SemiCircle` | `semi-circle` | Geometric |
| 8 | `Oval` | `oval` | Geometric |
| 9 | `Pill` | `pill` | Geometric |
| 10 | `Triangle` | `triangle` | Geometric |
| 11 | `Diamond` | `diamond` | Geometric |
| 12 | `ClamShell` | `clam-shell` | Geometric |
| 13 | `Pentagon` | `pentagon` | Geometric |
| 14 | `Gem` | `gem` | Geometric |
| 15 | `Sunny` | `sunny` | Star / Burst |
| 16 | `VerySunny` | `very-sunny` | Star / Burst |
| 17 | `Cookie4Sided` | `cookie-4` | Cookie |
| 18 | `Cookie6Sided` | `cookie-6` | Cookie |
| 19 | `Cookie7Sided` | `cookie-7` | Cookie |
| 20 | `Cookie9Sided` | `cookie-9` | Cookie |
| 21 | `Cookie12Sided` | `cookie-12` | Cookie |
| 22 | `Ghostish` | `ghostish` | Organic |
| 23 | `Clover4Leaf` | `clover-4` | Organic |
| 24 | `Clover8Leaf` | `clover-8` | Organic |
| 25 | `Burst` | `burst` | Star / Burst |
| 26 | `SoftBurst` | `soft-burst` | Star / Burst |
| 27 | `Boom` | `boom` | Star / Burst |
| 28 | `SoftBoom` | `soft-boom` | Star / Burst |
| 29 | `Flower` | `flower` | Organic |
| 30 | `Puffy` | `puffy` | Organic |
| 31 | `PuffyDiamond` | `puffy-diamond` | Organic |
| 32 | `PixelCircle` | `pixel-circle` | Pixel |
| 33 | `PixelTriangle` | `pixel-triangle` | Pixel |
| 34 | `Bun` | `bun` | Organic |
| 35 | `Heart` | `heart` | Organic |
