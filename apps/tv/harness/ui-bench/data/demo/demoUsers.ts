/** Qui regarde, dans l'artefact : la clé, le nom, le personnage de la troupe (`img/av/`). */
export const DEMO_USERS = {
  nora: { name: "Nora", character: "mistigri" },
  malo: { name: "Malo", character: "bambou" },
  ines: { name: "Inès", character: "huit" },
  theo: { name: "Théo", character: "frankie" },
  gigi: { name: "Mamie", character: "minuit" },
  sam: { name: "Sam", character: "goupil" },
  lou: { name: "Lou", character: "paillette" },
  ada: { name: "Ada", character: "orbite" },
  leo: { name: "Léo", character: "bip" },
  yan: { name: "Yan", character: "flocon" },
} as const;

export type DemoUser = keyof typeof DEMO_USERS;
