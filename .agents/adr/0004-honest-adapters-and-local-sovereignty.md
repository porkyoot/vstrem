# ADR-0004 : Adaptateurs honnêtes & Souveraineté locale

- **Statut** : Accepté
- **Périmètre** : `vstrem-adapters`, `vstrem`, `vstrem-camd`

## Contexte

Des implémentations "Potemkine" ont masqué des pannes réelles en simulant un succès silencieux (`PipeWireVideoSink` rapportant `pipewire=active` sans flux réel, génération d'un faux `VrmMetadata` lorsque le fichier `.vrm` est manquant) ou en invoquant des sous-processus externes (`curl`, `ffmpeg`) au runtime.

## Décision

1. **Politique "Fail Explicitly, Zero Potemkin Stubs"** : tout adaptateur dont le démon, le périphérique ou le fichier cible est absent ou invalide retourne explicitement `Disconnected` ou `Err(...)`. Les états dégradés remontent jusqu'à la télémétrie et à l'UI sans jamais falsifier un état nominal.
2. **Souveraineté locale stricte** : l'exécution runtime de `vstrem`, `vstremctl` et `vstrem-camd` est 100 % autonome en local, sans appel réseau ni orchestration de sous-processus média ou réseau externes.

## Interdictions formelles

- Interdiction de simuler `pipewire=active` ou tout état connecté sans flux/socket réel.
- Interdiction d'inventer un stub `VrmMetadata` en production lorsque le chemin VRM est manquant ou invalide (les fixtures synthétiques sont réservées aux tests et au mode `--app-sandbox` / `storybook` explicitement marqué).
- Interdiction d'invoquer `curl`, `wget` ou `ffmpeg` via `Command::new(...)` au runtime (`RUST-FORBIDDEN-SUBPROCESS`).

## Conséquences vérifiables

- Toute absence de fichier VRM ou de démon PipeWire produit une erreur typée ou un état `Disconnected` observable dans `vstremctl` et le HUD.
- `garde check` (`GF080`) garantit zéro sous-processus interdit et l'isolation stricte des `Command` dans les adaptateurs autorisés.
