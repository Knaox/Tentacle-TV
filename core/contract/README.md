# Réponses de référence — ce que Jellyfin et le serveur Tentacle répondent

Ce qui parle à un serveur se prouve HORS LIGNE : un test pose ces réponses sur le réseau de doublure
(`host.http.replay("jellyfin/….json")`) et vérifie ce que le cœur en fait.

Un fichier = un échange :

```json
{
  "about": "ce que l'échange montre, en une phrase",
  "source": "d'où vient la réponse (voir ci-dessous)",
  "method": "POST",
  "path": "/Users/AuthenticateByName",
  "status": 200,
  "body": { "…": "le JSON rendu" }
}
```

`body` est du JSON ; pour une réponse qui n'en est pas, `bodyText` (du texte). `path` est ce qui suit l'adresse
du serveur ; sans `?`, la requête est reconnue quels que soient ses paramètres.

## `source` : dire vrai

- `enregistré` — relevé sur un serveur réel (version dite), puis NEUTRALISÉ.
- `documenté` — écrit d'après la documentation de l'API et le code des clients d'aujourd'hui, PAS relevé. À
  remplacer par un enregistrement dès qu'un Jellyfin jetable est sous la main.
- `lu dans le code du serveur` — pour le serveur Tentacle, dont le code est dans ce dépôt : la forme vient de la
  route elle-même (`apps/backend/src/routes/…`), pas d'un serveur en marche.

## Neutraliser avant de commiter

Aucune adresse, aucun jeton, aucun identifiant de serveur ou de compte réel : les identifiants deviennent des
suites répétées (`11111111111111111111111111111111`), les jetons `jeton-factice-de-test`, les noms ceux des
comptes de test (`Knaoxtest`). gitleaks relit chaque commit.
