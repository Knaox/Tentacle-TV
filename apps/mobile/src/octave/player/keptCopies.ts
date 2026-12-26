/**
 * Les titres GARDÉS sur l'appareil, remis au moteur : il les lit depuis leur fichier, en ligne comme sans réseau, et y passe
 * même en cours d'écoute quand la copie s'achève. Remis quand l'ensemble des copies complètes change, jamais à chaque
 * octet transféré, et quand le compte change (le moteur oublie alors celles du précédent).
 */
import { setKeptPlayabilityLookup } from "@tentacle-tv/shared/octave";
import { onSessionChange } from "../../session/appSession";
import { keptMusicStore, subscribeKeptMusic } from "../offline/keptMusic";
import { keptMusicResourceUri } from "../../offline/engineMusicApi";
import { keptPlaybackSource } from "../offline/keptPlayback";

type KeptSources = Record<string, Record<string, unknown>>;

/** Les copies complètes, par clé de titre, avec leur fichier et leur pochette (l'écran verrouillé, sans réseau). */
function sources(): KeptSources {
  const given: KeptSources = {};
  for (const { trackKey, status, coverRel } of keptMusicStore.state().tracks) {
    if (status !== "complete") continue;
    const source = keptPlaybackSource(trackKey);
    if (source) given[trackKey] = { ...source, kept: { ...source.kept, coverUri: coverRel ? keptMusicResourceUri(coverRel) : null } };
  }
  return given;
}

const signature = () => keptMusicStore.state().tracks.filter((track) => track.status === "complete").map((track) => track.trackKey).join("|");

/** Donne les copies tout de suite, puis à chaque changement. Une fois, à l'ouverture de la musique. */
export function followKeptCopies(give: (sources: KeptSources) => void): void {
  let known: string | null = null;
  const sync = (force = false) => {
    const now = signature();
    if (!force && now === known) return;
    known = now;
    give(sources());
  };
  setKeptPlayabilityLookup((key) => keptPlaybackSource(key) !== null);
  subscribeKeptMusic(() => sync());
  onSessionChange(({ identity }) => { if (identity) sync(true); });
  sync(true);
}

