import { useCallback, useEffect, useRef, useState } from "react";
import { Platform } from "react-native";
import { useTranslation } from "react-i18next";
import {
  addPlayerPipListener, configurePlayerPip, enterPlayerPip, isPlayerPipSupported, resetPlayerPip,
} from "../../../modules/player-pip";
import { canOfferPip, pipAspect, pipSkipDelta, shouldAutoEnterPip, type PipAction, type PipState } from "../pip/pipPolicy";

interface Options extends PipState {
  picture: { width: number; height: number } | null;
  /** Les gestes de la petite fenêtre : les mêmes que ceux des boutons. */
  setPaused: (paused: boolean) => void;
  seekBy: (delta: number) => void;
  /** iOS : le lecteur en place ouvre la sienne. */
  enterOwn: () => void;
  /** Android : la fenêtre fermée ferme le lecteur. */
  onClosed: () => void;
}

export interface Pip {
  active: boolean;
  available: boolean;
  enter: () => void;
  /** iOS : le lecteur dit qu'elle s'est ouverte ou refermée. */
  heard: (active: boolean) => void;
}

const ANDROID = Platform.OS === "android";

/**
 * L'image dans l'image, sur UNE règle (`pipPolicy.ts`). iOS : chaque lecteur a la sienne (AVKit), qui s'ouvre d'elle-même en
 * quittant l'app. Android : l'activité entière (`player-pip`), armée pendant une lecture seulement ; ses gestes reviennent ici.
 */
export function usePip(options: Options): Pip {
  const { t } = useTranslation("player");
  const [active, setActive] = useState(false);
  const supported = useRef(ANDROID && isPlayerPipSupported()).current;
  const latest = useRef(options);
  latest.current = options;

  const { paused } = options;
  const autoEnter = shouldAutoEnterPip(options);
  const aspect = pipAspect(options.picture?.width, options.picture?.height);
  useEffect(() => {
    if (!supported) return;
    configurePlayerPip({
      autoEnter, playing: !paused, aspectWidth: aspect.width, aspectHeight: aspect.height,
      labels: { play: t("pip.play"), pause: t("pip.pause"), rewind: t("pip.back10"), forward: t("pip.forward10") },
    });
  }, [supported, autoEnter, paused, aspect.width, aspect.height, t]);

  useEffect(() => {
    if (!supported) return;
    const act = (action: PipAction) => {
      if (action === "play" || action === "pause") latest.current.setPaused(action === "pause");
      else latest.current.seekBy(pipSkipDelta(action));
    };
    const listening = [
      addPlayerPipListener("onPipModeChanged", (event) => setActive(event.active)),
      addPlayerPipListener("onPipAction", ({ action }) => act(action)),
      addPlayerPipListener("onPipClosed", () => latest.current.onClosed()),
    ];
    return () => {
      listening.forEach((one) => one?.remove());
      // Le lecteur s'en va : le reste de l'app n'ouvre pas de petite fenêtre.
      resetPlayerPip();
    };
  }, [supported]);

  const enter = useCallback(() => {
    if (ANDROID) void enterPlayerPip();
    else latest.current.enterOwn();
  }, []);
  return { active, available: canOfferPip(options) && (!ANDROID || supported), enter, heard: setActive };
}
