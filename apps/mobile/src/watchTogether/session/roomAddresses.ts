/** Les adresses de la soirée, du lecteur et de l'accueil. À part de `roomPaths` : une règle pure les lit sans ouvrir de route. */
export const HALL = "/watch-together";
export const AFFINITY = "/watch-together/affinity";

export const isPlayerPath = (path: string): boolean => path.startsWith("/watch/");
export const isHomePath = (path: string): boolean => path === "/" || path === "/index" || path === "/(tabs)";
