import { useLayoutEffect } from "react";
import type { PlayerSession } from "../session/playerSession";
import type { SessionView } from "../session/sessionView";
import { CastSurface } from "./CastSurface";
import { MpvSurface } from "./MpvSurface";
import { SystemSurface } from "./SystemSurface";
import type { SurfaceProps } from "./surface";
import { useFilmRefreshRate } from "./useFilmRefreshRate";

type Placed = Pick<SurfaceProps, "onPictureInPicture" | "onAirPlay" | "onPicture" | "subtitleFloor" | "picture">;

interface Props extends Placed {
  session: PlayerSession;
  view: SessionView;
}

/**
 * Le lecteur en place : celui que le moteur a choisi pour CETTE ouverture. Il peut en changer en pleine lecture (AirPlay, une
 * télé, un repli) : l'autre se monte, le premier s'en va.
 */
export function PlayerSurface({ session, view, ...placed }: Props) {
  const { load, item, rate } = view;
  // Page qui s'en va : le film se tait sur sa dernière image, sans que le bouton de lecture ne change.
  const paused = view.paused || view.closing;
  const refreshRate = useFilmRefreshRate(item?.frameRate ?? null);
  const number = load?.load ?? 0;
  // Le lecteur a reçu cette ouverture : les ordres qui la suivaient peuvent partir.
  useLayoutEffect(() => { if (number) session.tookLoad(number); }, [session, number]);
  if (!load) return null;
  const props: SurfaceProps = {
    ref: session.attach, load, teller: session.teller, clock: session.clock, paused, rate,
    onPausedByItself: session.heardPaused, onProgress: session.progressed, ...placed,
  };
  switch (load.engine) {
    case "mpv": return <MpvSurface {...props} refreshRate={refreshRate} />;
    case "system": return <SystemSurface {...props} />;
    case "cast": return <CastSurface {...props} />;
  }
}
