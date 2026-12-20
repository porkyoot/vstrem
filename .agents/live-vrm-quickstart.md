# Guide de Test Live VRM — Étapes 1 & 2 Complètes (`vstrem`, `vstremctl`, `vstrem-camd`)

À l'issue de l'Étape 2 (`E2-gui-split-stage-mvp.md`), `vstrem` est utilisable en mode headless/CLI et avec le **Studio Split-Stage 4-Plans** (14 écrans, double passe `wgpu` Live/Staged, Gizmos 3D interactifs, synthétiseur de particules GPU, terminal `System` Kitty TUI et `accesskit_winit` sous Wayland).

## 1. Lancer le Studio Graphique `vstrem` (`--preview-window`)

```bash
mise exec -- cargo run --release --bin vstrem -- \
  --avatar /chemin/vers/mon_avatar.vrm \
  --preview-window
```

- **Double passe `wgpu` (Safe-Stream Staging)** : `LiveTarget` alimente PipeWire (`Rgba8UnormSrgb` alpha pré-multiplié, `DMA-BUF` sous Wayland/DRM) et le moniteur `LiveStreamPiPMonitor` ; `StagedTarget` permet d'éditer l'avatar, l'apparence CIELAB/MToon, la physique SpringBones, les props `.GLB`, les particules et les ports sans perturber le direct avant `Appliquer au direct`.
- **Gizmos 3D spatiaux (exclusivement dans `StagedTarget`)** :
  - `screen-04` : anneaux de rotation sphérique XYZ cliquables/glissables à la souris (`L <-> R` miroir).
  - `screen-07` : réticule 3D de convergence oculaire déplaçable directement dans le viewport.
  - `screen-12` : gizmo combiné **Move + Scale** sur les props `.GLB` ancrés (`Head`, `RightHand`, `Chest`, `World Space`).
  - `screen-13` : volume filaire `Cone / Sphere / Box` de l'émetteur + synthétiseur de particules GPU (`▶ Test Burst / Replay`) et déclencheurs Instant FX sur `screen-01`.
- **Destination `System` (`screen-14`)** : zéro rendu 3D principal (uniquement `LiveTarget` + PiP), métriques temps réel (`FrameMetricsRing`), édition staged des ports (`OSC In`, `OSC Out`, `IPC`) avec rebind propre au commit, et `KittyCompatibleTuiLogTerminal` avec filtre de niveau, recherche Regex et copie presse-papiers Wayland anonymisée (`scrub.rs`).
- **Récepteur OSC/VMC** : écoute par défaut sur `127.0.0.1:39539` (`--osc-port <PORT>` pour changer).

## 2. Piloter l'avatar en direct avec `vstremctl` (dans un second terminal)

```bash
# Inspecter l'état complet (métadonnées VRM, FPS, PipeWire, OSC, caméra, vent)
mise exec -- cargo run --release --bin vstremctl -- status

# Changer d'expression, faire un clin d'œil ou déclencher des particules Stage FX
mise exec -- cargo run --release --bin vstremctl -- expression set happy
mise exec -- cargo run --release --bin vstremctl -- expression wink left
mise exec -- cargo run --release --bin vstremctl -- fx spawn confetti --ms 4000

# Activer le vent sur les SpringBones et ajuster la caméra
mise exec -- cargo run --release --bin vstremctl -- wind --on true --angle 45 --force 0.7 --gust 0.3
mise exec -- cargo run --release --bin vstremctl -- camera orbit --yaw 20 --pitch -5 --dist 0.0

# Ouvrir le cockpit TUI Solarized temps réel
mise exec -- cargo run --release --bin vstremctl -- top
```

## 3. Connecter le tracker webcam / mock OSC (`vstrem-camd`)

```bash
# Mode webcam (bascule automatiquement en --mock si /dev/video0 est absent)
mise exec -- cargo run --release --bin vstrem-camd -- --target 127.0.0.1:39539 --fps 30

# Forcer le mode mock synthétique 6DoF + clignements + bouche
mise exec -- cargo run --release --bin vstrem-camd -- --mock --target 127.0.0.1:39539
```

## 4. Validation E2E & Tableau de Bord Visuel Complet

```bash
# Exécute fmt, clippy -D warnings, ast-grep, garde check, cargo deny,
# cargo nextest (dont les 4 suites E2E visuelles 206a..206d), storybook --check-all
# et vérifie target/visual-diff/e2e/SUMMARY.md + all-e2e-filmstrips.png
mise exec -- task verify:e2e-visual
```
