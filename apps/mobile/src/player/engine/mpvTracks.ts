/**
 * Les pistes de mpv dans les mots du moteur, et l'inverse. mpv les numérote par sorte, à partir de 1 ; un sous-titre ajouté
 * se reconnaît à son adresse, celle que le moteur a donnée.
 */
import type { PlayerListedTrack } from "@tentacle-tv/core/generated/PlayerListedTrack";
import type { PlayerSubtitle } from "@tentacle-tv/core/generated/PlayerSubtitle";
import type { PlayerSubtitleFile } from "@tentacle-tv/core/generated/PlayerSubtitleFile";
import type { PlayerTracks } from "@tentacle-tv/core/generated/PlayerTracks";
import type { MpvTrack } from "../../../modules/mpv-player";

/** Le même fichier, écrit en adresse d'un côté, en chemin de l'autre. */
function bare(address: string): string {
  const path = address.startsWith("file://") ? address.slice("file://".length) : address;
  try {
    return decodeURIComponent(path);
  } catch {
    return path;
  }
}

const fileOf = (track: MpvTrack, files: readonly PlayerSubtitleFile[]): PlayerSubtitleFile | undefined =>
  track.external && track.externalFilename ? files.find((file) => bare(file.url) === bare(track.externalFilename ?? "")) : undefined;

function listed(track: MpvTrack, files: readonly PlayerSubtitleFile[]): PlayerListedTrack {
  return {
    id: String(track.id), language: track.lang ?? null, title: track.title ?? null, codec: track.codec ?? null,
    forced: track.forced, default: track.default, file: fileOf(track, files)?.key ?? null,
  };
}

export function tracksOf(tracks: readonly MpvTrack[], files: readonly PlayerSubtitleFile[], width: number | null): PlayerTracks {
  const audio = tracks.filter((track) => track.type === "audio");
  const subtitles = tracks.filter((track) => track.type === "sub");
  const reading = subtitles.find((track) => track.selected);
  const file = reading && fileOf(reading, files);
  const heard = audio.find((track) => track.selected);
  return {
    audio: audio.map((track) => listed(track, files)),
    subtitles: subtitles.map((track) => listed(track, files)),
    audioOn: heard ? String(heard.id) : null,
    subtitleOn: !reading ? { kind: "off" } : file ? { kind: "file", key: file.key } : { kind: "track", id: String(reading.id) },
    width,
  };
}

/** Ce que mpv doit faire pour montrer ce sous-titre. */
export type SubtitleMove = { kind: "off" } | { kind: "show"; id: number } | { kind: "add"; url: string } | { kind: "none" };

export function subtitleMove(subtitle: PlayerSubtitle, tracks: readonly MpvTrack[], files: readonly PlayerSubtitleFile[]): SubtitleMove {
  if (subtitle.kind === "off") return { kind: "off" };
  if (subtitle.kind === "track") return { kind: "show", id: Number(subtitle.id) };
  const file = files.find((known) => known.key === subtitle.key);
  if (!file) return { kind: "none" };
  const added = tracks.find((track) => track.type === "sub" && fileOf(track, files) === file);
  return added ? { kind: "show", id: added.id } : { kind: "add", url: file.url };
}
