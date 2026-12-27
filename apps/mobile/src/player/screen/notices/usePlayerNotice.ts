import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { PlayerSession } from "../../session/playerSession";
import type { SessionView } from "../../session/sessionView";
import type { PlayerNotice } from "./NoticeCard";

/** Le temps de lire « Masqué », et de l'annuler. */
const UNDO_MS = 6000;

/**
 * L'avis à montrer : UN seul, celui qui explique les autres. Jellyfin en panne d'abord, puis l'image qui n'arrive plus, puis la
 * qualité qui baisse. Le moteur les décide tous ; ici, leurs mots et leurs gestes.
 */
export function usePlayerNotice(session: PlayerSession, view: SessionView): PlayerNotice | null {
  const { t } = useTranslation(["player", "errors", "notices"]);
  /** Un blocage dont on a fermé l'avis : il ne revient pas pour ce flux. */
  const [closedStall, setClosedStall] = useState(0);
  const [hidden, setHidden] = useState(false);
  const { state, notice, load, ended } = view;
  if (ended) return null;

  const outage = state?.outage;
  if (outage) {
    const done = () => session.gesture({ kind: "outageSeen", occasion: outage.occasion });
    return {
      key: `outage:${outage.occasion}`, icon: "warning_circle-regular",
      title: t(outage.copy.titleKey), text: t(outage.copy.hintKey),
      action: outage.long ? { label: t("player:jellyfinOutage.retry"), run: () => session.gesture({ kind: "outageRetry" }) } : undefined,
      durationMs: outage.durationMs, onDone: done,
    };
  }

  const waiting = state?.waiting;
  const number = load?.load ?? 0;
  if (waiting?.kind === "stall" && closedStall !== number) {
    return {
      key: `stall:${number}`, icon: "warning_circle-regular",
      title: t("errors:stallTitle"), text: t(waiting.converted ? "errors:stallTranscode" : "errors:stallNetwork"),
      action: state?.quality.canLower
        ? { label: t("errors:actionLowerQuality"), run: () => { setClosedStall(number); session.gesture({ kind: "problem", key: "lowerQuality" }); } }
        : undefined,
      durationMs: null, onDone: () => setClosedStall(number),
    };
  }

  if (hidden) {
    return {
      key: "hidden", icon: "check-bold", title: t("player:qualityDropDismissed"),
      action: { label: t("notices:undo"), run: () => { setHidden(false); session.gesture({ kind: "qualityNoticeSeen", forever: false }); } },
      durationMs: UNDO_MS, onDone: () => setHidden(false),
    };
  }
  if (notice && view.started) {
    const { key, text, durationMs } = notice.notice;
    return {
      key, icon: "gear-regular", title: t("player:qualityDropTitle"), text: t(text.key, text.values),
      action: notice.forgettable
        ? { label: t("notices:dismissForGood"), run: () => { session.dropNotice(); setHidden(true); session.gesture({ kind: "qualityNoticeSeen", forever: true }); } }
        : undefined,
      durationMs, onDone: () => session.dropNotice(),
    };
  }
  return null;
}
