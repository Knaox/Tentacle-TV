import { BOOT_FILM } from "./bootFilm";
import { BootIntroHost } from "./BootIntroHost";
import { OpeningHost } from "./OpeningHost";

/** L'ouverture du démarrage autour de l'app : le film, ou celle de l'artefact (`bootFilm`). */
export const BootHost = BOOT_FILM ? BootIntroHost : OpeningHost;
