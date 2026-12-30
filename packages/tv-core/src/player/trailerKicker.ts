import { hasSubtitleMark, trailerKind, trailerLangFit } from "@tentacle-tv/shared";

type Translate = (key: string, options?: Record<string, unknown>) => string;

/**
 * La ligne au-dessus du titre d'une bande-annonce : « Bande-annonce, VOSTFR »,
 * « Bande-annonce, VF » quand son nom le dit, « Bande-annonce » sinon ; un
 * bonus (des coulisses, un entretien) garde son nom.
 */
export function trailerKicker(name: string | undefined, titleNames: readonly string[], locale: string, t: Translate): string {
  if (name && trailerKind({ Url: "", Name: name }, titleNames) === "other") return name;
  const fit = trailerLangFit({ Url: "", Name: name }, locale);
  const version = fit === "subtitled" || hasSubtitleMark(name) ? "VOSTFR" : fit === "dubbed" ? "VF" : null;
  return version && locale.startsWith("fr") ? t("player:tv.trailerVersion", { version }) : t("common:trailer");
}
