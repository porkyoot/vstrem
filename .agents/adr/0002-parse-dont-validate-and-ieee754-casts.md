# ADR-0002 : Parse, Don't Validate & Conversions IEEE-754 O(1)

- **Statut** : Accepté
- **Périmètre** : `vstrem-domain`, `vstrem-vrm`, `vstrem-ipc`, `vstrem-tokens`

## Contexte

Pour contourner les avertissements de Clippy sur les conversions numériques (`as`), certaines sessions ont introduit des contournements coûteux et opaques : `format!(...).parse::<Num>()`, boucles linéaires `(0_u8..=255).find(...)`, ou `format!("{x:?}")` pour produire des identifiants protocolaires/métiers. Par ailleurs, la validation partielle des assets VRM exposait des indices hors bornes au runtime.

## Décision

1. **Parse, Don't Validate** : les invariants numériques et structurels sont fermés dès la construction par des `newtype` validés (`UnitFloat`, `SignedUnitFloat`, `UnitQuat`). `LoadedVrmAsset` valide exhaustivement tous les indices, morph targets, os et textures à la désérialisation avant de quitter `vstrem-vrm`.
2. **Conversions numériques O(1)** : lorsque la conversion est arithmétique ou bit-à-bit sans perte, utiliser des conversions IEEE-754 `to_bits`/`from_bits` en O(1), `f64::from(...)` / `TryFrom`, ou des arithmétiques entières explicites vérifiées par `proptest`.
3. **Identifiants protocolaires explicites** : implémenter `as_str(&self) -> &'static str` ou `Display` via un `match` `const fn` exhaustif pour tout identifiant protocolaire ou métier.

## Interdictions formelles

- Interdiction formelle d'utiliser `format!(...).parse::<Num>()`, `.to_string().parse::<Num>()` ou des boucles `(0_u8..=255).find(...)` pour convertir des nombres.
- Interdiction d'utiliser `format!("{x:?}")` en production hors `tracing::*`, `log::*`, `#[error(...)]`, `Err(...)` et tests (`RUST-DEBUG-FORMAT-SERIALIZATION`).

## Conséquences vérifiables

- `garde check` (`GF080`) et `cargo clippy -- -D warnings` passent sans aucun contournement textuel.
- Les conversions IEEE-754 et les `newtype` sont couverts par des invariants `proptest` et un score de mutation de 100 %.
