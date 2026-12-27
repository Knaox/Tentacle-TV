/** Ce que la lecture fait toute seule, pour ce compte, partout. Hors ligne, le dernier choix connu s'applique et se change ; le compte suit au retour. */
import type { ReactNode } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery, useStillWatchingTrial } from "@tentacle-tv/api-client";
import type { HandheldPlayback } from "@tentacle-tv/core/generated/HandheldPlayback";
import type { HandheldPlaybackChange } from "@tentacle-tv/core/generated/HandheldPlaybackChange";
import type { HandheldStillWatching } from "@tentacle-tv/core/generated/HandheldStillWatching";
import type { StillWatchingChoice } from "@tentacle-tv/core/generated/StillWatchingChoice";
import { Bone, Button, Panel, Row, SegmentRow, SwitchRow, Txt } from "@/kit";
import { ChoiceRow } from "../parts/ChoiceSheet";
import { useRefused } from "../parts/useRefused";
import type { SectionProps } from "./SectionBody";
import { LanguageRow } from "./LanguageRow";

const READ = { domain: "accounts", type: "handheldPlayback" } as const;

/** Ce qu'un geste change à l'image, avant la réponse. */
function shown(view: HandheldPlayback, change: HandheldPlaybackChange): HandheldPlayback {
  const still = (settings: Partial<HandheldStillWatching["settings"]>) => (
    view.stillWatching ? { ...view, stillWatching: { ...view.stillWatching, settings: { ...view.stillWatching.settings, ...settings } } } : view
  );
  switch (change.setting) {
    case "intros": return { ...view, intros: change.value };
    case "nextAutoPlay": return { ...view, nextAutoPlay: change.value };
    case "stillWatching": return still({ enabled: change.value });
    case "stillWatchingAfter": return still({ afterMs: change.value });
    case "stillWatchingCountdown": return still({ countdownMs: change.value });
    case "language": return { ...view, language: change.value };
  }
}

export function usePlaybackPrefs() {
  const query = useCoreQuery(READ);
  const { run } = useCoreGesture({
    ask: (change: HandheldPlaybackChange) => ({ domain: "accounts", type: "handheldPlaybackSet", change }),
    show: (change, cache) => cache.patch(READ, (view) => shown(view, change)),
    refused: useRefused(),
  });
  return { view: query.data, status: query.status, set: run };
}

export function AccountPlayback({ has, children }: Pick<SectionProps, "has"> & { children?: ReactNode }) {
  const { t } = useTranslation(["settingsMobile", "preferences"]);
  const { view, status, set } = usePlaybackPrefs();
  const intros = [
    { key: "off", label: t("playback.introsOff"), hint: t("playback.introsOffHint") },
    { key: "button", label: t("playback.introsButton"), hint: t("playback.introsButtonHint") },
    { key: "auto", label: t("playback.introsAuto"), hint: t("playback.introsAutoHint") },
  ] as const;
  if (status === "loading") return <Panel loose style={st.waiting}>{[0, 1, 2].map((i) => <Bone key={i} height={34} rank={i} />)}</Panel>;
  return (
    <>
      <Panel>
        {view && has("intros") ? (
          <SegmentRow
            title={t("playback.intros")} note={intros.find((one) => one.key === view.intros)?.hint} options={intros} value={view.intros}
            onChange={(value) => void set({ setting: "intros", value })}
          />
        ) : null}
        {view && has("nextAutoPlay") ? (
          <SwitchRow title={t("playback.nextAutoPlay")} note={t("playback.nextAutoPlayHint")} on={view.nextAutoPlay} onChange={(value) => void set({ setting: "nextAutoPlay", value })} />
        ) : null}
        {view?.stillWatching && has("stillWatching") ? (
          <SwitchRow
            title={t("preferences:stillWatchingTitle")} note={t("me.stillWatchingNote")} on={view.stillWatching.settings.enabled}
            onChange={(value) => void set({ setting: "stillWatching", value })}
          />
        ) : null}
        {view?.stillWatching?.settings.enabled && has("stillWatching") ? <Durations still={view.stillWatching} which="after" set={set} /> : null}
        {view?.stillWatching?.settings.enabled && has("stillWatching") ? <Durations still={view.stillWatching} which="countdown" set={set} /> : null}
        {view?.stillWatching?.settings.enabled && has("stillWatching") ? <Trial /> : null}
        {children}
        {has("language") ? <LanguageRow onChoose={(value) => void set({ setting: "language", value })} /> : null}
      </Panel>
      {!view ? <Txt kind="note" tone="ink3" style={st.kept}>{t("me.accountSilent")}</Txt> : view.kept ? <Txt kind="note" tone="ink3" style={st.kept}>{t("me.keptHere")}</Txt> : null}
    </>
  );
}

/** « Demander après », « Temps pour répondre » : les durées que le moteur offre, déjà en mots. */
function Durations({ still, which, set }: { still: HandheldStillWatching; which: "after" | "countdown"; set: (change: HandheldPlaybackChange) => unknown }) {
  const { t } = useTranslation("preferences");
  const words = (one: StillWatchingChoice) => t(one.label.key as "preferences:stillWatchingHours", { count: one.label.count ?? 0 });
  const after = which === "after";
  return (
    <ChoiceRow
      title={t(after ? "stillWatchingAfter" : "stillWatchingCountdown")}
      options={still[which].map((one) => ({ key: String(one.ms), label: words(one) }))}
      value={String(after ? still.settings.afterMs : still.settings.countdownMs)}
      onChange={(key) => void set({ setting: after ? "stillWatchingAfter" : "stillWatchingCountdown", value: Number(key) })}
    />
  );
}

/** Voir la question sans attendre des heures : armée une fois, pour la prochaine lecture. */
function Trial() {
  const { t } = useTranslation("preferences");
  const { armed, arm, cancel } = useStillWatchingTrial();
  return (
    <Row
      title={t("stillWatchingTrialTitle")} note={armed ? t("stillWatchingTrialArmed") : t("stillWatchingTrialHint")}
      right={<Button size="small" onPress={armed ? cancel : arm}>{armed ? t("cancel") : t("stillWatchingTrialStart")}</Button>}
    />
  );
}

const st = StyleSheet.create({ waiting: { gap: 18 }, kept: { marginTop: 10, marginHorizontal: 2 } });
