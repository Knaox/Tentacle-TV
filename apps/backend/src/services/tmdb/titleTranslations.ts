/**
 * Les TITRES TRADUITS d'une fiche TMDB (`translations`), réduits à « langue → titre ».
 * Une fiche se demande en anglais ; un titre recommandé qui n'arrive que par elle
 * s'affichait donc en anglais au milieu d'une page française.
 */
export interface RawTranslations {
  translations?: Array<{ iso_639_1?: string; iso_3166_1?: string; data?: { title?: string; name?: string } }>;
}

/** Pur : « fr-FR » → « Le Prestige », pour les seules langues qui ont un titre à elles. */
export function slimTranslations(raw: RawTranslations | undefined): Record<string, string> {
  const out: Record<string, string> = {};
  for (const t of raw?.translations ?? []) {
    const title = (t.data?.title || t.data?.name || "").trim();
    if (title && t.iso_639_1 && t.iso_3166_1) out[`${t.iso_639_1}-${t.iso_3166_1}`] = title;
  }
  return out;
}

/** Pur : le titre dans la langue du serveur — la région exacte, sinon la langue ; `null` si TMDB n'en a pas. */
export function titleIn(titles: Readonly<Record<string, string>> | undefined, language: string | null): string | null {
  if (!titles || !language) return null;
  if (titles[language]) return titles[language];
  const lang = language.slice(0, 2);
  const home = titles[`${lang}-${lang.toUpperCase()}`];
  if (home) return home;
  const any = Object.keys(titles).find((k) => k.startsWith(`${lang}-`));
  return any ? titles[any] : null;
}

/** Langues qui s'écrivent autrement qu'en alphabet latin : un titre original y reste lisible. */
const OTHER_SCRIPTS = new Set(["ar", "be", "bg", "bn", "el", "fa", "he", "hi", "hy", "ja", "ka", "kn", "ko", "mk", "ml", "mr", "ru", "sr", "ta", "te", "th", "uk", "ur", "zh"]);
const NOT_LATIN = /[^\P{L}\p{Script=Latin}]/u;

/**
 * Pur : un titre lisible par qui lit la langue du serveur. Sans traduction, une liste TMDB rend le
 * titre ORIGINAL — « मुन्ना भाई » au milieu d'une page française : l'anglais de la fiche vaut mieux.
 */
export function readableTitle(title: string, english: string, language: string | null): string {
  if (!language || OTHER_SCRIPTS.has(language.slice(0, 2)) || !NOT_LATIN.test(title)) return title;
  return english.trim() && !NOT_LATIN.test(english) ? english : title;
}
