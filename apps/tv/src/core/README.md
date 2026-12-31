# Comment un écran TV interroge le moteur

Le moteur Rust (`core/`), le même que sur le bureau et le mobile, est dans l'app et démarre à chaque lancement. Il décide ; l'écran
affiche. Une règle changée dans `core/` change partout : n'en écris pas une seconde ici.

## Lire

```tsx
const fiche = useCoreQuery({ domain: "library", type: "ficheView", itemId });
if (fiche.status === "loading") return <Silhouette />;
if (fiche.status === "refused") return <Panne code={fiche.code} />;
return <Fiche {...fiche.data} />;
```

- Tout vient de `@tentacle-tv/api-client` : `useCoreQuery`, `useCorePages` (une grille, page par page), `useCorePrefetch` (demander
  d'avance ce que le focus va ouvrir), `useCoreEvent`, `useWhenTexts` et les autres textes. La réponse est typée d'après la question.
- L'écran ne dit JAMAIS combien de temps la réponse vaut ni ce qui la périme : le moteur le sait (`freshness/`). Pas de `staleTime`,
  pas d'`invalidateQueries`.
- **Une question par écran ou par rangée, jamais par carte ni par rendu.** `select` prend un morceau : le composant ne se redessine
  que si ce morceau change. L'exemple réel, de bout en bout : `useServerLabel.ts`, lu par Réglages › Compte et À propos.
- Un écran recouvert (sous une fiche, sous le lecteur) garde ce qu'il montre et ne se relit qu'en revenant devant : c'est fait une
  fois pour tous (`EngineScreen`, dans `AppNavigator`).

## Écrire

```tsx
const favorite = useCoreGesture({
  ask: (on: boolean) => ({ domain: "library", type: "setUserData", toggle: "favorite", itemId, on }),
  show: (on, cache) => cache.patch(question, (view) => ({ ...view, isFavorite: on })),   // tout de suite ; défait s'il refuse
});
favorite.run(true);
```

⚠️ **Un geste qui range une clé `tentacle_*` de l'app** : ouvre cette clé dans tv-core `engine/engineKeys.ts` ET retire l'écriture
TypeScript, dans le même commit. Sinon le natif refuse l'écriture, et le geste échoue.

Hors d'un écran : `askEngine(intention)`, qui rend `{ ok, data }` ou `{ ok: false, code }`. Ne lève jamais.

## Trouver la question

`packages/core/src/generated/Intent.ts` les liste toutes ; la réponse d'une question a le même `type`. Le mobile a déjà branché
presque tous ses écrans : cherche `domain: "library", type: "…"` dans `apps/mobile/src`, prends la même. Une réponse qui ne va pas à
la télé (une image trop grande, un champ qui manque) se corrige dans `core/`, pas ici.

## La session : qui la tient

| | Qui écrit `tentacle_token`, `tentacle_user`… | Comment l'autre l'apprend |
|---|---|---|
| Jumelée à un serveur Tentacle | l'app (`src/auth/`) | `coreBoot.ts` : le moteur relit la session dès que le stockage l'a prise |
| Directe (un Jellyfin seul) | le moteur | `tvStorage` est à jour avant que sa réponse n'arrive |

**Changer de profil, déjumeler : rien à faire.** Une question posée pendant que le moteur relit la session attend la bonne ; ce qui
était au profil d'avant s'oublie. N'écris jamais une clé de session autrement que par `tvStorage`.

## S'il ne démarre pas

`EngineDownRedesign` (page « Tentacle n'a pas pu démarrer », un bouton « Réessayer ») est monté et ÉTEINT : aucun écran n'a encore
besoin du moteur. **Le premier écran qui n'a plus d'autre chemin que lui passe `SCREENS_NEED_ENGINE` à vrai**, dans ce fichier.

## Construire

```sh
sh core/tools/build-apple.sh tvos-sim        # simulateur ; `tvos` : l'appareil
sh core/tools/build-android.sh arm64-v8a     # puis ./gradlew … -PreactNativeArchitectures=arm64-v8a
```

`TENTACLE_JELLYFIN_DIRECT=1` devant : la connexion directe compilée (éteinte d'office, `tv.yml` › `jellyfin_direct`). Une app d'essai
se construit deux fois plus vite avec `CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
CARGO_PROFILE_RELEASE_OPT_LEVEL=1` ; jamais pour mesurer ni livrer. Un changement de JavaScript ne demande aucune construction.

Deux React Query : la TV est en v4, le mobile en v5. Les crochets du moteur marchent sur les deux (`readOptions.ts`, api-client) ;
un `useQuery` écrit à la main, non.
