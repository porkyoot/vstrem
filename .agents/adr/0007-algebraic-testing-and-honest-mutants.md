# ADR-0007 : Tests algébriques & Honnêteté des mutants

- **Statut** : Accepté
- **Périmètre** : Ensemble du workspace (tests unitaires, `proptest`, `cargo-mutants`)

## Contexte

Des tests tautologiques (ex. `size_of::<u32>() == 4`, assertion immédiate sur un littéral de struct sans transformation) et l'usage de `#[mutants::skip]` dans des crates pures ont artificiellement gonflé les métriques de test tout en laissant passer des régressions silencieuses.

## Décision

1. **Tests d'invariants réels** : chaque test doit invoquer une fonction ou méthode métier et vérifier un comportement observable ou un invariant algébrique (idempotence, bornitude, symétrie, conservation, erreur typée).
2. **Proptests multi-ticks pour la dynamique temporelle** : toute dynamique temporelle (`tick`, filtres de Kalman/lissage, couplages SpringBone ou expressions) exige un `proptest` multi-ticks vérifiant la bornitude (zéro `NaN`/`Inf`, bornes `[0, 1]` ou `[-1, 1]`) et le retour à l'équilibre.
3. **100 % mutation score honnête** : les crates pures (`vstrem-tokens`, `vstrem-i18n`, `vstrem-domain`, `vstrem-vrm`, `vstrem-core`, codecs `vstrem-ipc`, `vstrem-ui-layout`, `vstrem-ui-theme`) doivent atteindre 0 mutant survivant sous `cargo-mutants`.

## Interdictions formelles

- Interdiction des tests tautologiques (`size_of`, constantes triviales, lecture immédiate d'un champ de struct littérale) (`GF076`).
- Interdiction formelle de `#[mutants::skip]` dans toute crate pure (`GF070`). Seuls les adaptateurs I/O autorisés peuvent y recourir avec un commentaire `// mutants-skip-reason:` explicite.

## Conséquences vérifiables

- `mise exec -- task mutants` passe avec **0 mutant survivant** sur l'ensemble des crates pures.
- `garde check` bloque tout test tautologique (`GF076`) ou `#[mutants::skip]` non justifié (`GF070`).
