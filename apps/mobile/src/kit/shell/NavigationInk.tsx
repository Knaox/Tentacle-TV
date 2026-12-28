/**
 * La couleur des boutons de navigation d'Android : foncés sur une page claire, blancs sur une scène. Comme `StatusBar`, le
 * dernier monté l'emporte et rend la main en partant : la coquille dit celle de l'app, une scène plein écran dit la sienne.
 */
import { useEffect, useId } from "react";
import { setNavigationInk } from "../../../modules/system-bars";
import { createInkStack } from "./navigationInkStack";

const inks = createInkStack((ink) => setNavigationInk(ink === "dark"));

export function NavigationInk({ ink }: { ink: "dark" | "light" }): null {
  const id = useId();
  useEffect(() => { inks.say(id, ink); }, [id, ink]);
  useEffect(() => () => inks.leave(id), [id]);
  return null;
}
