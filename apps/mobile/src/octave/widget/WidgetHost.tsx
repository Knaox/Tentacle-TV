/**
 * LES WIDGETS D'OCTAVE, côté page, montés avec la musique de l'app : répondre à leur lien, et dire au moteur que les playlists du
 * compte sont là quand Octave est ouvert. Ce qu'ils montrent, la dernière écoute gardée, l'effacement à un autre compte : tout est
 * au moteur (`octave.widget`), et le natif dessine.
 */
import { useEffect, useSyncExternalStore } from "react";
import { useRootNavigationState } from "expo-router";
import { askCore, useCorePrefetch, useCoreQuery, useCoreSession, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { MusicPlaylistDetail } from "@tentacle-tv/shared/music";
import { readWhoGate, subscribeWhoGate } from "@/family/who/whoGate";
import { hasPlaylistsWidget } from "../../../modules/octave-audio";
import { playFrom } from "../pages/env/playFrom";
import { goToMusicPage } from "../player/goToMusicPage";
import { canPlayMusic, music, resumeLast } from "../player/music";
import { openListening } from "../player/openListening";
import { octavePaths } from "../route/octavePaths";
import { takeWidgetAsk, widgetAsks, type WidgetAsk } from "./widgetLink";

export function WidgetHost({ inOctave }: { inOctave: boolean }) {
  const session = useCoreSession();
  if (!session) return null;
  return (
    <>
      <WidgetArrival />
      {inOctave && hasPlaylistsWidget ? <WidgetPlaylists key={`${session.serverUrl}|${session.userId}`} /> : null}
    </>
  );
}

/** Le lien d'un widget : pris une fois, « Qui regarde ? » passé. */
function WidgetArrival() {
  const waiting = useSyncExternalStore(widgetAsks.subscribe, widgetAsks.get, widgetAsks.get);
  const home = useSyncExternalStore(subscribeWhoGate, readWhoGate, readWhoGate).phase === "closed";
  const read = useCorePrefetch();
  const routed = Boolean(useRootNavigationState()?.key);
  useEffect(() => {
    if (!waiting || !home || !routed) return;
    const ask = takeWidgetAsk();
    if (ask) void answer(ask, read);
  }, [waiting, home, routed, read]);
  return null;
}

async function answer(ask: WidgetAsk, read: ReturnType<typeof useCorePrefetch>): Promise<void> {
  if (ask.kind === "resume") {
    if (await resumeLast()) openListening();
    else goToMusicPage(octavePaths.home);
    return;
  }
  // La page d'abord : hors ligne, ou si la playlist n'est plus là, c'est elle qui le dit.
  goToMusicPage(octavePaths.playlist(ask.id));
  const playlist = (await read({ domain: "octave", type: "musicRows", call: "playlist", id: ask.id })) as MusicPlaylistDetail | undefined;
  const tracks = playlist?.entries.map((entry) => entry.track) ?? [];
  if (tracks.length > 0 && canPlayMusic()) playFrom(music, tracks, 0, `playlist:${ask.id}`);
}

/** Les playlists du compte ont été lues, ou ont changé : le moteur les donne au widget, les dernières écoutées devant. */
function WidgetPlaylists() {
  const playlists = useCoreQuery({ domain: "octave", type: "musicRows", call: "playlists" }).data;
  useEffect(() => {
    if (playlists) void whenCoreDoorSettled().then((door) => door && askCore(door, { domain: "octave", type: "widgetPlaylists" }));
  }, [playlists]);
  return null;
}
