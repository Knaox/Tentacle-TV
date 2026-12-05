/**
 * Octave — les mots des SUGGESTIONS (espace `music`, clé `suggestions`, vague 4M) : la lecture continue et
 * « Enrichir » une playlist. Communs au bureau, au web et au mobile — jamais le mot « téléchargement ».
 */
export default {
  badge: "Suggestion",
  continuous: {
    label: "Lecture continue",
    hint: "Quand la file se termine, Octave enchaîne sur des titres choisis pour vous. Sans effet tant que la répétition est activée.",
    heading: "Suggestions pour la suite",
  },
  enrich: {
    label: "Enrichir",
    hint: "Des titres choisis pour vous se glissent dans la playlist. Ils n'y sont pas ajoutés.",
    turnOn: "Activer Enrichir",
    turnOff: "Désactiver Enrichir",
    refresh: "Autres suggestions",
    add: "Ajouter à la playlist",
    block: "Ne plus proposer",
    preparing: "Recherche de suggestions…",
    empty: "Aucune suggestion pour l'instant.",
    added: "Ajouté à la playlist",
    blocked: "Ce titre ne sera plus proposé",
    failed: "Les suggestions ne répondent pas pour l'instant.",
    keptAfter_one: "Gardé sur cet appareil après {{count}} écoute complète",
    keptAfter_other: "Gardé sur cet appareil après {{count}} écoutes complètes",
  },
};
