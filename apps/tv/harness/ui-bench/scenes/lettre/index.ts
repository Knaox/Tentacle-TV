import { ACCUEIL } from "./accueil";
import { BIBLIOTHEQUES } from "./bibliotheques";
import { CADRE } from "./cadre";
import { ENTRER } from "./entrer";
import { FICHES } from "./fiches";
import { LECTEUR } from "./lecteur";
import { RECHERCHE } from "./recherche";
import { REGLAGES } from "./reglages";

/** Les pages de l'artefact, un fichier par axe : chacun n'écrit que dans le sien. */
export const LETTRE_SCENES = [...ENTRER, ...CADRE, ...ACCUEIL, ...BIBLIOTHEQUES, ...RECHERCHE, ...FICHES, ...LECTEUR, ...REGLAGES];
