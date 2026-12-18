# ADR-0003 : Orthogonalité du DAG Cargo & Deep Modules

- **Statut** : Accepté
- **Périmètre** : Workspace Cargo (`crates/*`)

## Contexte

L'accumulation de dépendances transverses, le découpage arbitraire de fichiers approchant 250 lignes en fichiers-poubelles (`*_aux.rs`, `*_helpers.rs`, `batch_b.rs`) et l'inclusion de shaders inline dégradent la modularité, alourdissent les binaires légers (`vstrem-camd`) et violent le principe de responsabilité unique (SRP).

## Décision

1. **Orthogonalité du graphe Cargo** : `vstrem-domain` et `vstrem-core` ne dépendent ni de l'i18n UI (`vstrem-i18n`), ni du rendu (`wgpu`/`egui`), ni de l'OS. Les parseurs et codecs purs (`vstrem-vrm`, codecs OSC/VMC/VRCFT dans `vstrem-ipc`) restent isolés des adaptateurs d'effets de bord afin que `vstrem-camd` ne compile aucune brique GUI/GPU.
2. **Deep Modules métier** : lorsqu'un fichier approche `max_file_lines` (250 lignes), extraire un *Deep Module* métier cohérent exposant une interface simple et encapsulant ses champs privés.
3. **Shaders dédiés** : tout shader WGSL réside dans un fichier `.wgsl` dédié, jamais en chaîne inline non vérifiée au milieu du code Rust.

## Interdictions formelles

- Interdiction absolue de créer des fichiers `*_aux.rs`, `*_helper.rs`, `*_helpers.rs`, `*_util.rs`, `*_utils.rs`, `*_misc.rs`, `*_tmp.rs` ou nommés d'après un lot de tickets (ex. `batch_a`, `batch_b`).
- Interdiction d'introduire des dépendances cycliques (`GF071`) ou de faire dépendre `vstrem-core` / `vstrem-domain` / `vstrem-camd` de crates UI/GPU.

## Conséquences vérifiables

- `garde check` valide le DAG Cargo (`GF071`, `GF072`) et l'absence de fichiers-poubelles.
- `cargo tree -p vstrem-camd` ne contient aucune dépendance `egui` ou `wgpu` UI.
