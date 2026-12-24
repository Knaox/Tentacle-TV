import type { PersonaEvent, PersonaSignal, PersonaUniverse } from "./benchPersona";

/**
 * L'ÉTALON des conseils (test/reco-bench/etalon) : ce qu'un bon conseiller
 * proposerait à un profil, ou à qui a aimé un titre, et ce qu'il ne proposerait
 * jamais. Écrit à la main, en clair (« Dark (2017) tv »), puis figé : le banc
 * ne fait que le lire. Pur ; la résolution des titres en identifiants TMDB
 * est à l'appelant.
 */

/** Un titre cité par l'étalon : « Titre (année) », suivi de « tv » pour une série. */
export interface EtalonTitle {
  title: string;
  year: number | null;
  mediaType: "movie" | "tv";
}

export interface EtalonAdvice extends EtalonTitle {
  why: string;
}

export interface EtalonEvent extends EtalonTitle {
  signal: PersonaSignal;
  episodes?: number;
  daysAgo?: number;
}

export interface EtalonProfile {
  id: string;
  label: string;
  /** L'historique vient d'un persona du dépôt (même identifiant) ; sinon il est ici. */
  fromPersona: boolean;
  history: EtalonEvent[];
  /** Du plus sûr au moins sûr. */
  advice: EtalonAdvice[];
  never: EtalonAdvice[];
  neverUniverses: PersonaUniverse[];
}

export interface EtalonPair {
  title: EtalonTitle;
  advice: EtalonTitle[];
  never: EtalonTitle[];
  /** Une ligne sur trois, gardée pour le verdict. */
  heldOut: boolean;
}

const SIGNALS: Readonly<Record<string, PersonaSignal>> = { "H+": "loved", "H=": "watched", Hx: "abandoned", "H-": "refused" };

/** « Dark (2017) tv » → titre, année, type. */
export function parseEtalonTitle(raw: string): EtalonTitle {
  const m = /^(.*?)(?:\s+\((\d{4})\))?(\s+tv)?$/.exec(raw.trim());
  return { title: (m?.[1] ?? raw).trim(), year: m?.[2] ? Number(m[2]) : null, mediaType: m?.[3] ? "tv" : "movie" };
}

/** La clé lisible d'un titre de l'étalon, celle du fichier de résolution. */
export function etalonTitleKey(t: EtalonTitle): string {
  return `${t.title} (${t.year ?? "?"})${t.mediaType === "tv" ? " tv" : ""}`;
}

function adviceOf(raw: string): EtalonAdvice {
  const at = raw.lastIndexOf(" : ");
  return { ...parseEtalonTitle(at < 0 ? raw : raw.slice(0, at)), why: at < 0 ? "" : raw.slice(at + 3).trim() };
}

function eventOf(raw: string, signal: PersonaSignal): EtalonEvent {
  const episodes = /\sep=(\d+)/.exec(raw);
  const days = /\sj=(\d+)/.exec(raw);
  return {
    ...parseEtalonTitle(raw.replace(/\s(?:ep|j)=\d+/g, "")),
    signal,
    ...(episodes ? { episodes: Number(episodes[1]) } : {}),
    ...(days ? { daysAgo: Number(days[1]) } : {}),
  };
}

const linesOf = (text: string): string[] => text.split("\n").map((l) => l.trim()).filter((l) => l && !l.startsWith("#"));

export function parseEtalonProfiles(text: string): EtalonProfile[] {
  const out: EtalonProfile[] = [];
  for (const line of linesOf(text)) {
    if (line.startsWith("@")) {
      const [id, label, origin] = line.slice(1).split("|").map((s) => s.trim());
      out.push({ id, label, fromPersona: origin === "persona", history: [], advice: [], never: [], neverUniverses: [] });
      continue;
    }
    const profile = out[out.length - 1];
    if (!profile) throw new Error(`étalon : ligne avant tout profil : ${line}`);
    if (line.startsWith("!!")) profile.neverUniverses.push(...(line.slice(2).split(",").map((s) => s.trim()) as PersonaUniverse[]));
    else if (line.startsWith("!")) profile.never.push(adviceOf(line.slice(1).trim()));
    else if (line.startsWith("+")) profile.advice.push(adviceOf(line.slice(1).trim()));
    else {
      const signal = SIGNALS[line.slice(0, 2)];
      if (!signal) throw new Error(`étalon : ligne illisible : ${line}`);
      profile.history.push(eventOf(line.slice(2).trim(), signal));
    }
  }
  return out;
}

const HELD_OUT_EVERY = 3;

export function parseEtalonPairs(text: string): EtalonPair[] {
  return linesOf(text).map((line, i) => {
    const [left, rest = ""] = line.split(" > ");
    const [advice, never = ""] = rest.split(" | ");
    const list = (raw: string) => raw.split(/;\s+/).map((s) => s.trim()).filter(Boolean).map(parseEtalonTitle);
    return { title: parseEtalonTitle(left), advice: list(advice), never: list(never), heldOut: (i + 1) % HELD_OUT_EVERY === 0 };
  });
}

/** L'historique d'un profil, une fois ses titres résolus ; un titre inconnu en sort. */
export function eventsOf(profile: EtalonProfile, keyOf: (t: EtalonTitle) => string | null): PersonaEvent[] {
  return profile.history.flatMap((e) => {
    const key = keyOf(e);
    return key ? [{ key, title: e.title, signal: e.signal, ...(e.episodes ? { episodes: e.episodes } : {}), ...(e.daysAgo != null ? { daysAgo: e.daysAgo } : {}) }] : [];
  });
}
