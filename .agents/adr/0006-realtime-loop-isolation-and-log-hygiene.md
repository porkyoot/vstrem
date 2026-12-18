# ADR-0006 : Isolation de la boucle temps-réel & Hygiène des logs

- **Statut** : Accepté
- **Périmètre** : `vstrem`, `vstrem-ipc`, `vstrem-telemetry`, `vstrem-adapters`

## Contexte

Des `.await` IPC bloquants en ligne dans la boucle de rendu 60/120 Hz, des readbacks GPU->CPU synchrones sans consommateur actif, des écoutes réseau permissives et une journalisation non assainie exposent le moteur à des drops de frames et à des fuites de secrets ou d'injections de terminal (ANSI / OSC 52).

## Décision

1. **Isolation de la boucle temps-réel 60/120 Hz** : la boucle de rendu/simulation n'exécute aucun `.await` IPC bloquant en ligne. Les requêtes asynchrones sont déportées via `tokio::spawn` encadré par un sémaphore borné et un timeout explicite.
2. **Readback GPU->CPU conditionnel** : aucun readback synchrone GPU->CPU n'est déclenché sans consommateur mémoire actif (ex. flux PipeWire ou capture explicite).
3. **Sûreté réseau & socket Unix** : tout bind réseau par défaut cible `127.0.0.1` uniquement. Le socket Unix vérifie `is_socket()` avant connexion/nettoyage et applique strictement le mode `0o600`.
4. **Hygiène des logs** : toute chaîne destinée aux logs ou à la télémétrie passe par `scrub_sensitive_log_text`, éliminant les séquences d'échappement ANSI/OSC 52 ainsi que les adresses IP, jetons et secrets dans les payloads JSON/KV.

## Interdictions formelles

- Interdiction d'exécuter un `.await` réseau/IPC synchrone ou un `poll(Maintain::Wait)` bloquant sans consommateur dans la boucle 60/120 Hz.
- Interdiction d'émettre des logs non assainis contenant des séquences ANSI brutes ou des secrets/IP non masqués.

## Conséquences vérifiables

- Le jitter de frame reste indépendant de la latence des clients IPC/MCP.
- Les tests de `vstrem-telemetry` et `vstrem-ipc` vérifient le masquage ANSI/OSC 52/JSON/KV et les permissions `0o600`.
