import { useTranslation } from "react-i18next";
import type { PlayerSession } from "../../session/playerSession";
import type { SessionView } from "../../session/sessionView";
import type { PlayerNotice } from "./NoticeCard";

/**
 * L'avis à montrer : UN seul, que le moteur choisit (`screen.advice`). Ici, ses mots et son geste ; chassé, ou son temps fini,
 * on le lui dit.
 */
export function usePlayerNotice(session: PlayerSession, view: SessionView): PlayerNotice | null {
  const { t } = useTranslation(["player", "errors", "notices"]);
  const advice = view.state?.screen?.advice;
  if (!advice) return null;
  const { key } = advice;
  const onDone = () => session.gesture({ kind: "adviceSeen" });
  const action = (label: string) => ({ label, run: () => session.gesture({ kind: "adviceTaken" }) });
  switch (advice.kind) {
    case "outage": return {
      key, icon: "warning_circle-regular", title: t(advice.copy.titleKey), text: t(advice.copy.hintKey),
      action: advice.long ? action(t("player:jellyfinOutage.retry")) : undefined, durationMs: advice.durationMs, onDone,
    };
    case "stall": return {
      key, icon: "warning_circle-regular", title: t("errors:stallTitle"), text: t(advice.converted ? "errors:stallTranscode" : "errors:stallNetwork"),
      action: advice.canLower ? action(t("errors:actionLowerQuality")) : undefined, durationMs: null, onDone,
    };
    case "qualityHidden": return {
      key, icon: "check-bold", title: t("player:qualityDropDismissed"), action: action(t("notices:undo")), durationMs: advice.durationMs, onDone,
    };
    case "quality": return {
      key, icon: "gear-regular", title: t("player:qualityDropTitle"), text: t(advice.notice.text.key, advice.notice.text.values),
      action: advice.forgettable ? action(t("notices:dismissForGood")) : undefined, durationMs: advice.notice.durationMs, onDone,
    };
  }
}
