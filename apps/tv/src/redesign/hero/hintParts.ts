/**
 * Une indication de touche écrite d'un trait (« Maintenir OK : plus
 * d'options », « Hold OK for more options ») en deux : la touche, dans sa
 * pastille, et ce qu'elle fait (`KeyHint`). Les textes restent ceux de
 * l'i18n, communs aux deux télécommandes.
 */
export interface HintParts {
  key: string;
  label: string;
}

const HOLD = /^(Hold OK)\s+(.+)$/i;

export function hintParts(said: string): HintParts {
  // L'apostrophe des livres, comme dans l'artefact.
  const text = said.replace(/'/g, "’");
  const colon = text.indexOf(":");
  if (colon > 0) return { key: text.slice(0, colon).trim(), label: text.slice(colon + 1).trim() };
  const held = HOLD.exec(text);
  return held ? { key: held[1], label: held[2] } : { key: "OK", label: text };
}
