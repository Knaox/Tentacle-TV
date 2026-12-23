// « Mue » : ce que la refonte du bureau ajoute (la colonne, le retour, les thèmes de couleurs).
export default {
  column: {
    video: "Video",
    collapse: "Collapse the sidebar",
    expand: "Expand the sidebar",
    others: "Others",
    customize: "Customize the sidebar",
    customizeHint: "Drag by the handle to reorder. Whatever you remove stays under “Others”.",
    inColumn: "In the sidebar",
    inOthers: "Under “Others”",
    empty: "The sidebar is empty: add what you want to see here.",
    add: "Add to the sidebar",
    remove: "Remove from the sidebar",
    administrator: "Administrator",
  },
  account: {
    switch: "Switch",
    openProfile: "Open {{name}}’s profile",
  },
  back: {
    hint: "Back to “{{page}}”",
  },
  theme: {
    ink: "Ink",
    lagoon: "Lagoon",
    abyss: "Abyss",
    moss: "Moss",
    gold: "Black gold",
    ember: "Ember",
    cherry: "Cherry",
    silver: "Silver",
    custom: "Yours",
  },
  film: {
    keep: "Keep my theme",
    blend: "Blend",
    take: "Take its colors",
  },
  scene: {
    left: "{{time}} left",
    minutes: "{{count}} min",
    hours: "{{hours}} h {{minutes}}",
    episode: "Season {{season}}, episode {{episode}}",
    special: "Special {{episode}}",
  },
} as const;
