/** Un code tel qu'on le lit à voix haute : « 482 913 », « K7M4 PQ2X » ; quatre signes restent d'un bloc. */
export function spacedCode(code: string): string {
  if (code.length <= 4) return code;
  const half = Math.ceil(code.length / 2);
  return `${code.slice(0, half)} ${code.slice(half)}`;
}

/** L'adresse d'un serveur telle qu'on la dit : sans son protocole ni sa barre finale. */
export const serverHost = (url: string): string => url.replace(/^https?:\/\//i, "").replace(/\/+$/, "");
