// Le catalogue de la référence : un lot par zone du brief (§ 2). Une route = { id, zone, owner, title, path,
// account?, states?, pre?, notes?, shortcuts? } ; `path` peut être une fonction des identifiants du banc.
import { coquille } from "./coquille.mjs";
import { bienvenue, connexion, profils } from "./comptes.mjs";
import { fiche } from "./fiche.mjs";
import { lecteur } from "./lecteur.mjs";
import { admin } from "./admin.mjs";
import { pages, reglages } from "./comptes2.mjs";
import { octave } from "./octave.mjs";
import { accueil, bibliotheque, listes, pourVous, pourVousUne, recherche } from "./parcourir.mjs";
import { survey, survey2, surveyAdmin, surveyOut } from "./survey.mjs";
import { coeur as extCoeur, demandes as extDemandes, musique as extMusique } from "./extensions.mjs";

export const LOTS = { coquille, lecteur, connexion, bienvenue, profils, accueil, bibliotheque, listes, recherche, "pour-vous": pourVous, "pour-vous-une": pourVousUne, fiche, admin, reglages, pages, octave,
  "ext-demandes": extDemandes, "ext-musique": extMusique, "ext-coeur": extCoeur,
  arpentage: survey, "arpentage-hors-session": surveyOut, "arpentage-2": survey2, "arpentage-admin": surveyAdmin };
