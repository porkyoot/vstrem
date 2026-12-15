# Guide de Test Live VRM — Étape 1 Complète (`vstrem`, `vstremctl`, `vstrem-camd`)

À l'issue de l'Étape 1 (`E1-noyau-vrm-mvp.md`), `vstrem` est immédiatement utilisable avec un vrai fichier `.vrm` (VRM 0.x ou VRM 1.0).

## 1. Lancer `vstrem` avec un avatar `.vrm` et la fenêtre de prévisualisation

```bash
mise exec -- cargo run --release --bin vstrem -- \
  --avatar /chemin/vers/mon_avatar.vrm \
  --preview-window
```

- **Rendu hors-écran PipeWire** : toujours actif en arrière-plan (`Rgba8UnormSrgb` alpha pré-multiplié transparent, `DMA-BUF` sous Wayland/DRM avec fallback mémoire universel).
- **Fenêtre `--preview-window`** : clic-gauche glissé pour orbiter la caméra, molette pour zoomer.
- **Récepteur OSC/VMC** : écoute par défaut sur `0.0.0.0:39539` (`--osc-port <PORT>` pour changer).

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
