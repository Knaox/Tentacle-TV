# Retraits du TypeScript

Un fichier JSON par session (`<session>.json`) : les règles TypeScript que le cœur sait remplacer. La garde
`core/tools/retired-ts-check.mjs` (appelée par `check.sh` et par `quality.yml`) tient le registre au vrai. Format et
sens de `keptFor` : en tête de la garde.

Depuis la vague 5.0, tout est à `"keptFor": "clients"` : le registre venait du clone du chantier, où le mobile et la TV
étaient déjà branchés ; ici, aucun client TypeScript ne l'est encore. Les deux règles à `null` (`directFlag.ts`,
`directSearch.ts`) visent des fichiers que ce dépôt n'a jamais eus. Une règle change de valeur le jour où les clients
passent au cœur, dans le commit qui les branche.
