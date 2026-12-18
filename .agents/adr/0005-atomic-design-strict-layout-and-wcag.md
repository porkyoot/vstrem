# ADR-0005 : Atomic Design strict, Layout déterministe & WCAG 2.2 AA

- **Statut** : Accepté
- **Périmètre** : `vstrem-ui-layout`, `vstrem-ui-theme`, `vstrem-adapters` (`ui_painter`), `vstrem`

## Contexte

Plusieurs dérives UI ont cassé l'architecture 4 plans : pages applicatives enfermées dans `storybook/`, oubli de `LayoutNode::Box` dans les visiteurs de layout, uniformes GPU SDF partagés globalement par type de shader au lieu d'être instanciés par widget, et paires de contraste insuffisantes (notamment `on_tertiary/tertiary`).

## Décision

1. **Hiérarchie Atomic Design stricte** : `atoms -> molecules -> organisms -> templates -> pages` vit dans le code applicatif hors de `storybook/`. Le code de production hors `#[cfg(test)]` et hors binaire storybook dédié n'importe jamais `storybook`.
2. **Indexation exhaustive en un seul parcours** : le résolveur et le peintre construisent un index `BTreeMap<WidgetId, &LayoutNode>` en un seul parcours couvrant tous les conteneurs (`Container`, `Box`, `TonalInspectorCard`, etc.).
3. **Uniformes GPU SDF par `WidgetId`** : chaque instance de widget SDF possède ses propres uniformes/ressources indexés par `WidgetId` (jamais partagés globalement par type de shader).
4. **WCAG 2.2 AA & `accesskit`** : toute paire portant du texte courant (y compris `on_tertiary/tertiary`) respecte un ratio de contraste `>= 4.5:1` ; le pont `accesskit` reste actif avec des `bounds` réels et une navigation clavier complète.
5. **Validation CI obligatoire** : `audit_layout_strict` doit passer avec **0 violation** en `fr-FR` et en `en-US` (Desktop `48dp` et VR `56px`/`64dp`).

## Interdictions formelles

- Interdiction de placer `pages*` ou `templates*` dans `storybook/` ou d'importer `storybook` depuis un module de production (`GF072`).
- Interdiction d'omettre une variante de `LayoutNode` dans les visiteurs de layout (`match` exhaustif obligatoire).

## Conséquences vérifiables

- `mise exec -- task storybook:verify` valide 0 violation `audit_layout_strict` en `fr-FR` et `en-US`.
- Les tests de propriété de `vstrem-ui-theme` prouvent le contraste `>= 4.5:1` sur toutes les paires de texte.
