# ADR-0001 : Séparation stricte Observed vs Derived dans le Functional Core

- **Statut** : Accepté
- **Périmètre** : `vstrem-domain`, `vstrem-core`

## Contexte

Des mutations destructives en place dans les fonctions `tick` du Functional Core ont provoqué des boucles de rétroaction divergentes (par exemple sur `EyeWide` et `CheekSquint`), en écrasant ou ré-injectant des observations externes (`tracked_blendshapes`) dans l'état dérivé. De plus, l'allocation et le clonage de `BTreeMap` sur le tas à 60/120 Hz dégradent la prévisibilité temps-réel pour des domaines finis de taille connue.

## Décision

1. **Séparation algébrique `Observed` vs `Derived`** : les tampons d'observation externes (`tracked_blendshapes`, entrées OSC, état brut des périphériques) sont stockés séparément des états simulés et des projections finales calculées par des fonctions pures totales telles que `resolve_effective_blendshapes`.
2. **Immutabilité des observations dans `tick`** : aucune fonction `tick` (ou réducteur temporel) ne mute un tampon d'observation externe. Les effets de couplage, de lissage ou de clignement sont calculés uniquement dans la projection dérivée ou dans un état interne dédié.
3. **Tableaux fixes `Copy` pour domaines finis** : toute fonction totale sur un domaine fini connu (52 blendshapes ARKit, 8 slots caméra, 5 ratios d'aspect) utilise des tableaux fixes `Copy` indexés par enum (`[T; N]`), et non des `BTreeMap` allouées ou clonées sur le tas à chaque frame.

## Interdictions formelles

- Interdiction de muter `tracked_blendshapes` ou tout champ `Observed` à l'intérieur d'un `tick` ou d'un filtre temporel.
- Interdiction d'allouer ou de cloner des `BTreeMap` / `HashMap` à 60/120 Hz pour représenter des domaines finis statiques.

## Conséquences vérifiables

- `resolve_effective_blendshapes` est une fonction pure, totale et idempotente vis-à-vis des observations d'entrée.
- Des `proptest` multi-ticks prouvent qu'à observation constante, l'état dérivé reste borné et converge vers son point d'équilibre sans divergence.
