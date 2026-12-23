// « Mue » : ce que la refonte du bureau ajoute (la colonne, le retour, les thèmes de couleurs).
export default {
  column: {
    video: "Vidéo",
    collapse: "Replier la colonne",
    expand: "Déplier la colonne",
    others: "Autres",
    customize: "Personnaliser la colonne",
    customizeHint: "Glissez par la poignée pour réordonner. Ce que vous retirez reste rangé sous « Autres ».",
    inColumn: "Dans la colonne",
    inOthers: "Sous « Autres »",
    empty: "La colonne est vide : ajoutez ce que vous voulez y voir.",
    add: "Ajouter à la colonne",
    remove: "Retirer de la colonne",
    administrator: "Administrateur",
  },
  account: {
    switch: "Changer",
    openProfile: "Ouvrir le profil de {{name}}",
  },
  back: {
    hint: "Revenir à « {{page}} »",
  },
  theme: {
    ink: "Encre",
    lagoon: "Lagon",
    abyss: "Abysse",
    moss: "Mousse",
    gold: "Or noir",
    ember: "Braise",
    cherry: "Cerise",
    silver: "Argent",
    custom: "Le vôtre",
  },
  film: {
    keep: "Garder mon thème",
    blend: "Mélanger",
    take: "Prendre ses couleurs",
  },
  scene: {
    // La ligne de faits et les vignettes de la scène de l'accueil.
    left: "Encore {{time}}",
    minutes: "{{count}} min",
    hours: "{{hours}} h {{minutes}}",
    episode: "Saison {{season}}, épisode {{episode}}",
    special: "Hors-série {{episode}}",
  },
} as const;
