/** Ce qui ne vaut que sur cet appareil : le thème, le verre, les sous-titres, le réseau, le lecteur, l'ouverture. */
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useBootIntroSetting, useBootSoundSetting } from "@/bootIntro/bootIntroSettings";
import { Panel, Row, SegmentRow, SwitchRow, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import type { DataSaverSetting } from "@/offline/dataSaverStore";
import { useDataSaverActive, useDataSaverSetting } from "@/offline/useDataSaver";
import { setEngineSetting, useEngineSettings } from "@/player/engine/engineSettings";
import { ENGINE_HINT_KEYS } from "@/player/engine/playerSettingsPlatforms";
import { useThemeMode } from "@/theme";
import { SliderRow } from "../parts/SliderRow";
import { playerHere } from "../playerHere";
import { playerOptionsHere } from "../playerOptions";
import type { SectionProps } from "./SectionBody";

const percent = (value: number) => `${Math.round(value)} %`;
const SAVER_HINT = { auto: "saverModeAutoHint", on: "saverModeOnHint", off: "saverModeOffHint" } as const;

export function DevicePlayback({ has }: Pick<SectionProps, "has">) {
  const { t } = useTranslation(["settingsMobile", "preferences", "downloads"]);
  const { mode, setMode, liquidGlass } = useThemeMode();
  const player = useEngineSettings();
  const saver = useDataSaverSetting();
  const saving = useDataSaverActive();
  const here = useMemo(playerHere, []);
  const saverHint = t(`downloads:${SAVER_HINT[saver.setting]}`);
  return (
    <Panel>
      {has("theme") ? (
        <SegmentRow
          title={t("preferences:theme")} value={mode} onChange={setMode}
          options={[{ key: "light", label: t("preferences:themeLight") }, { key: "dark", label: t("preferences:themeDark") }, { key: "auto", label: t("preferences:themeAuto") }]}
        />
      ) : null}
      {has("liquidGlass") ? <SwitchRow title={t("preferences:liquidGlassTitle")} note={t("me.glassNote")} on={liquidGlass.enabled} onChange={liquidGlass.setEnabled} /> : null}
      {has("subtitleSize") ? (
        <SliderRow
          title={t("playback.subtitleSize")} value={player.subtitleScale} min={0.5} max={2} step={0.1} say={(value) => percent(value * 100)}
          ends={[t("preferences:subtitleScaleSmall"), t("preferences:subtitleScaleLarge")]} onDone={(value) => setEngineSetting("subtitleScale", Math.round(value * 10) / 10)}
        />
      ) : null}
      {has("subtitlePosition") ? (
        <SliderRow
          title={t("playback.subtitlePosition")} value={player.subtitlePosition} min={50} max={100} step={5} say={percent}
          ends={[t("preferences:subtitlePositionHigh"), t("preferences:subtitlePositionLow")]} onDone={(value) => setEngineSetting("subtitlePosition", Math.round(value))}
        />
      ) : null}
      {has("dataSaver") ? (
        <SegmentRow<DataSaverSetting>
          title={t("playback.dataSaver")} note={saving ? `${saverHint} ${t("downloads:saverActiveNow")}.` : saverHint} value={saver.setting} onChange={saver.setSetting}
          options={[{ key: "auto", label: t("downloads:saverModeAuto") }, { key: "on", label: t("downloads:saverModeOn") }, { key: "off", label: t("downloads:saverModeOff") }]}
        />
      ) : null}
      {has("engine") ? (
        <SegmentRow
          title={t("playback.engine")} note={t(`preferences:${ENGINE_HINT_KEYS[here.platform][player.engine]}` as "preferences:videoEngineAutoHint")}
          value={player.engine} onChange={(value) => setEngineSetting("engine", value)}
          options={[{ key: "auto", label: t("playback.engineAuto") }, { key: "native", label: t("playback.engineSystem") }, { key: "mpv", label: t("playback.engineAdvanced") }]}
        />
      ) : null}
      {has("engineOptions") ? <PlayerOptions /> : null}
    </Panel>
  );
}

/** Les cas particuliers du lecteur, dans leur feuille : on n'y touche que si quelque chose se lit mal. */
function PlayerOptions() {
  const { t } = useTranslation(["settingsMobile", "preferences"]);
  const settings = useEngineSettings();
  const options = useMemo(() => playerOptionsHere(playerHere()), []);
  const [open, setOpen] = useState(false);
  return (
    <>
      <Row title={t("playback.engineOptions")} note={options.map((one) => t(`preferences:${one.id}`)).join(", ")} onPress={() => setOpen(true)} />
      <Sheet visible={open} onClose={() => setOpen(false)} label={t("playback.engineOptions")}>
        <SheetScroll>
          <Title size="card">{t("playback.engineOptions")}</Title>
          <Txt kind="note" tone="ink2" style={{ marginTop: 8, marginBottom: 8 }}>{t("playback.engineOptionsHint")}</Txt>
          {options.map(({ id, setting }) => (
            <SwitchRow key={id} title={t(`preferences:${id}`)} note={t(`preferences:${id}Hint`)} on={settings[setting]} onChange={(on) => setEngineSetting(setting, on)} />
          ))}
        </SheetScroll>
      </Sheet>
    </>
  );
}

/** L'ouverture du lancement ; sans animation, le son n'a rien à accompagner. */
export function OpeningRows() {
  const { t } = useTranslation("settingsMobile");
  const [intro, setIntro] = useBootIntroSetting();
  const [sound, setSound] = useBootSoundSetting();
  return (
    <>
      <SwitchRow title={t("boot.intro")} note={t("boot.introHint")} on={intro} onChange={setIntro} />
      <SwitchRow title={t("boot.sound")} note={t("boot.soundHint")} on={sound} disabled={!intro} onChange={setSound} />
    </>
  );
}
