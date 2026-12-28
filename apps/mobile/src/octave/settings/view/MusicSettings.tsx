/**
 * Octave (mobile) — les réglages qui ne touchent QUE la musique, sur cet appareil : l'apparence, la lecture, le hors ligne et le
 * démarrage. Chaque ligne écrit le réglage de l'appareil (`../octaveSettings.ts`).
 */
import { memo } from "react";
import { useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import { Caption, Panel, Row, SegmentRow, SwitchRow } from "@/kit";
import { ChoiceRow } from "@/me/parts/ChoiceSheet";
import { SliderRow } from "@/me/parts/SliderRow";
import { setBackgroundTransfers, setWifiOnly, useBackgroundTransfers, useWifiOnly } from "@/offline/settings";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useThemeMode } from "@/theme";
import { offlineEntryHint } from "../../account/offlineEntryHint";
import { useOfflineSurface } from "../../offline/musicOfflineContext";
import { useKeptTransferSummary } from "../../offline/useKeptTransfers";
import { setCrossfadeMs, useCrossfadeMs } from "../../player/musicSettings";
import { octaveAutoSync, octaveContinuous, octaveLiquidGlass, octaveSkipLaunchPin, octaveStartup, octaveTheme } from "../octaveSettings";
import { RetestConnectionRow } from "./RetestConnectionRow";

export const LooksSettings = memo(function LooksSettings() {
  const { t } = useTranslation("octaveShell");
  const { liquidGlass } = useThemeMode();
  const glass = octaveLiquidGlass.use();
  const options = [
    { key: "same", label: t("appearance.themeSame") }, { key: "light", label: t("appearance.themeLight") }, { key: "dark", label: t("appearance.themeDark") },
  ] as const;
  return (
    <>
      <Caption>{t("settings.appearance")}</Caption>
      <Panel>
        <SegmentRow title={t("appearance.theme")} note={t("appearance.caption")} options={options} value={octaveTheme.use()} onChange={octaveTheme.set} />
        {/* Le verre natif n'existe que là où le système le sait : ailleurs, ni ligne ni trace. */}
        {liquidGlass.supported ? <SwitchRow title={t("appearance.glass")} on={glass} onChange={octaveLiquidGlass.set} /> : null}
      </Panel>
    </>
  );
});

export const PlaybackSettings = memo(function PlaybackSettings() {
  const { t } = useTranslation(["octaveShell", "music"]);
  const ms = useCrossfadeMs();
  // Ses bornes et sa durée d'office sont au moteur.
  const limits = useCoreQuery({ domain: "octave", type: "crossfadeLimits" }).data;
  // Le serveur sait suggérer, ou la ligne n'a aucun effet : elle n'est pas là.
  const suggests = useCoreFeature("octave.continuous");
  const continuous = octaveContinuous.use();
  return (
    <>
      <Caption>{t("octaveShell:crossfade.section")}</Caption>
      <Panel>
        <SwitchRow
          title={t("octaveShell:crossfade.label")} note={t("octaveShell:crossfade.hint")} on={ms > 0} disabled={!limits}
          onChange={(on) => { if (limits) setCrossfadeMs(on ? limits.defaultMs : 0); }}
        />
        {limits && ms > 0 ? (
          <SliderRow
            title={t("octaveShell:crossfade.duration")} value={ms / 1000} min={limits.minS} max={limits.maxS} step={1}
            say={(count) => t("octaveShell:crossfade.seconds", { count })} onDone={(seconds) => setCrossfadeMs(seconds * 1000)}
          />
        ) : null}
        {suggests ? <SwitchRow title={t("music:suggestions.continuous.label")} note={t("music:suggestions.continuous.hint")} on={continuous} onChange={octaveContinuous.set} /> : null}
      </Panel>
    </>
  );
});

/** Hors ligne : la musique gardée, retrouver le réseau, la tenue à jour et les transferts. Ni droit ni panne : rien. */
export const OfflineSettings = memo(function OfflineSettings() {
  const { t } = useTranslation(["musicOffline", "offline"]);
  const offline = useOfflineMode();
  // « Tenir à jour » n'existe que pour qui peut garder : le compte de l'appareil, son droit, et un serveur qui le sait.
  const { visible: shown, library: keeps } = useOfflineSurface();
  const autoSync = octaveAutoSync.use();
  const cellular = !useWifiOnly();
  const behind = useBackgroundTransfers();
  if (!shown && !keeps && !offline) return null;
  return (
    <>
      <Caption>{t("musicOffline:autosync.section")}</Caption>
      <Panel>
        {offline ? <RetestConnectionRow /> : null}
        {shown ? <KeptRow /> : null}
        {keeps ? <SwitchRow title={t("musicOffline:autosync.label")} note={t("musicOffline:autosync.short")} on={autoSync} onChange={octaveAutoSync.set} /> : null}
        {keeps ? <SwitchRow title={t("offline:wifiOnly")} note={t("offline:wifiOnlyDesc")} on={cellular} onChange={(on) => setWifiOnly(!on)} /> : null}
        {keeps ? <SwitchRow title={t("offline:backgroundTransfers")} note={t("offline:backgroundTransfersDesc")} on={behind} onChange={setBackgroundTransfers} /> : null}
      </Panel>
    </>
  );
});

/** « Sur cet appareil », et où en sont les transferts. */
function KeptRow() {
  const { t } = useTranslation(["octaveShell", "musicOffline"]);
  const router = useRouter();
  const hint = offlineEntryHint(useKeptTransferSummary());
  const note = hint.kind === "running" ? t("octaveShell:account.offlineRunning", { left: hint.left, percent: hint.percent })
    : hint.kind === "paused" ? t("octaveShell:account.offlinePaused", { count: hint.count })
      : hint.kind === "failed" ? t("octaveShell:account.offlineFailed", { count: hint.count }) : t("octaveShell:account.offlineHint");
  return <Row title={t("musicOffline:view.title")} note={note} onPress={() => router.push(octavePaths.device as Href)} />;
}

export const StartSettings = memo(function StartSettings() {
  const { t } = useTranslation(["octaveShell", "music"]);
  const skipPin = octaveSkipLaunchPin.use();
  const options = [
    { key: "last", label: t("music:mode.startupLast") }, { key: "octave", label: t("music:mode.startupOctave") }, { key: "tentacle", label: t("music:mode.startupTentacle") },
  ] as const;
  return (
    <>
      <Caption>{t("octaveShell:settings.startup")}</Caption>
      <Panel>
        <ChoiceRow title={t("music:mode.startupLabel")} lead={t("music:mode.startupHint")} options={options} value={octaveStartup.use()} onChange={octaveStartup.set} />
        <SwitchRow title={t("octaveShell:launchPin.label")} note={t("octaveShell:launchPin.hint")} on={skipPin} onChange={octaveSkipLaunchPin.set} />
      </Panel>
    </>
  );
});
