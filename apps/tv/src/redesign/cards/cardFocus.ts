import { TV_STAGE } from "@tentacle-tv/theme";
import { focusScale } from "../render/focusScale";

/**
 * Le focus d'une carte : le cadre blanc (`FocusFrame`), partout le même. Sur
 * Apple TV seulement, l'image grossit un peu, depuis son centre, et un reflet
 * bref la traverse ; sur Android TV, rien d'autre que le cadre.
 *
 * Ce qui SUIT l'agrandissement lit `CARD_FOCUS_SCALE` : 1 là où rien ne grossit.
 */
export const CARD_FOCUS_SCALE: number = focusScale(TV_STAGE.focus.cardScale);
