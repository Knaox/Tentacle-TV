/**
 * LES WIDGETS D'OCTAVE, côté page, montés avec la musique de l'app : répondre à leur lien, et leur donner les playlists du compte
 * quand Octave est ouvert. Un téléphone sans widgets natifs : tout se tait.
 */
import { useEffect, useState, useSyncExternalStore } from "react";
import { useRootNavigationState } from "expo-router";
import { askCore, useCoreSession, useMusicPlaylistReader, useMusicPlaylists, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { MusicPlaylist } from "@tentacle-tv/shared/music";
import { playlistCoverUrls } from "@tentacle-tv/shared/music";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import { readWhoGate, subscribeWhoGate } from "@/family/who/whoGate";
import { octaveWidget } from "../../../modules/octave-audio";
import { playFrom } from "../pages/env/playFrom";
import { goToMusicPage } from "../player/goToMusicPage";
import { canPlayMusic, music } from "../player/music";
import { openListening } from "../player/openListening";
import { recentFirst } from "./lastListening";
import { followAccount, followListening, mayGivePlaylists, recentOrder, recentPlaylists, resumeListening } from "./widgetFeed";
import { takeWidgetAsk, widgetAsks, type WidgetAsk } from "./widgetLink";

/** Autant que le widget en propose au choix. */
const GIVEN = 20;

export function WidgetHost({ inOctave }: { inOctave: boolean }) {
  const session = useCoreSession();
  // Le compte suivi, l'ancien effacé : alors seulement on répond à un lien, et on donne les playlists.
  const [followed, setFollowed] = useState<string | null>(null);
  useEffect(() => { void followAccount(session).then(setFollowed); }, [session]);
  useEffect(followListening, []);
  if (!session || !followed) return null;
  return (
    <>
      <WidgetArrival />
      {inOctave && octaveWidget.available ? <WidgetPlaylists key={followed} /> : null}
    </>
  );
}

/** Le lien d'un widget : pris une fois, « Qui regarde ? » passé. */
function WidgetArrival() {
  const waiting = useSyncExternalStore(widgetAsks.subscribe, widgetAsks.get, widgetAsks.get);
  const home = useSyncExternalStore(subscribeWhoGate, readWhoGate, readWhoGate).phase === "closed";
  const read = useMusicPlaylistReader();
  const routed = Boolean(useRootNavigationState()?.key);
  useEffect(() => {
    if (!waiting || !home || !routed) return;
    const ask = takeWidgetAsk();
    if (ask) void answer(ask, read);
  }, [waiting, home, routed, read]);
  return null;
}

async function answer(ask: WidgetAsk, read: ReturnType<typeof useMusicPlaylistReader>): Promise<void> {
  if (ask.kind === "resume") {
    if (await resumeListening()) openListening();
    else goToMusicPage(octavePaths.home);
    return;
  }
  // La page d'abord : hors ligne, ou si la playlist n'est plus là, c'est elle qui le dit.
  goToMusicPage(octavePaths.playlist(ask.id));
  const playlist = await read(ask.id).catch(() => null);
  const tracks = playlist?.entries.map((entry) => entry.track) ?? [];
  if (tracks.length > 0 && canPlayMusic()) playFrom(music, tracks, 0, `playlist:${ask.id}`);
}

function WidgetPlaylists() {
  const playlists = useMusicPlaylists().data;
  const order = useSyncExternalStore(recentOrder.subscribe, recentOrder.get, recentOrder.get);
  useEffect(() => { if (playlists) void givePlaylists(playlists); }, [playlists, order]);
  return null;
}

/** Les playlists, leur jaquette telle que l'app la montre : quatre pochettes, ou une. Le moteur rend leurs adresses lisibles. */
async function givePlaylists(playlists: readonly MusicPlaylist[]): Promise<void> {
  if (!mayGivePlaylists()) return;
  const shown = recentFirst(playlists, recentPlaylists(), (one) => one.jellyfinId).slice(0, GIVEN).map((one) => {
    const urls = playlistCoverUrls(one);
    return { one, raw: urls.length >= 4 ? urls.slice(0, 4) : urls.slice(0, 1) };
  });
  const door = await whenCoreDoorSettled();
  const told = door ? await askCore(door, { domain: "octave", type: "artworkSources", urls: shown.flatMap(({ raw }) => raw) }) : null;
  const ready = told?.ok ? [...told.data] : [];
  octaveWidget.playlists(shown.map(({ one, raw }) => ({
    id: one.jellyfinId, name: one.name, tracks: one.trackCount, covers: ready.splice(0, raw.length), stamp: raw.join("|"),
  })));
}
