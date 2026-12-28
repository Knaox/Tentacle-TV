/** APPARENCE : clair ou sombre, vos couleurs, ce qu'un film en fait, puis la langue et l'ouverture. Tout ce qui change l'allure de l'app, à un seul endroit. */
import { useTranslation } from "react-i18next";
import { Panel, SegmentRow, SwitchRow } from "@/kit";
import { useBootIntroSetting, useBootSoundSetting } from "@/bootIntro/bootIntroSettings";
import { useThemeMode } from "@/theme";
import { ScopeCaption } from "../parts/ScopeTag";
import { usePlaybackPrefs } from "./AccountPlayback";
import { ColorsSection } from "./ColorsSection";
import { LanguageRow } from "./LanguageRow";
import type { SectionProps } from "./SectionBody";

export function AppearanceSection({ here, has }: SectionProps) {
  const { t } = useTranslation(["settingsMobile", "preferences"]);
  const { mode, setMode, liquidGlass } = useThemeMode();
  return (
    <>
      <Panel>
        {has("theme") ? (
          <SegmentRow
            title={t("preferences:theme")} value={mode} onChange={setMode}
            options={[{ key: "light", label: t("preferences:themeLight") }, { key: "dark", label: t("preferences:themeDark") }, { key: "auto", label: t("preferences:themeAuto") }]}
          />
        ) : null}
        {has("liquidGlass") ? <SwitchRow title={t("preferences:liquidGlassTitle")} note={t("me.glassNote")} on={liquidGlass.enabled} onChange={liquidGlass.setEnabled} /> : null}
      </Panel>
      <ScopeCaption>{t("me.colorsTitle")}</ScopeCaption>
      <ColorsSection />
      {has("language") ? (
        <>
          <ScopeCaption scope={here.entries.language}>{t("me.languageGroup")}</ScopeCaption>
          <Panel><AppLanguage /></Panel>
        </>
      ) : null}
      {has("bootIntro") ? (
        <>
          <ScopeCaption scope="device">{t("boot.group")}</ScopeCaption>
          <Panel><OpeningRows /></Panel>
        </>
      ) : null}
    </>
  );
}

function AppLanguage() {
  const { set } = usePlaybackPrefs();
  return <LanguageRow onChoose={(value) => void set({ setting: "language", value })} />;
}

/** L'ouverture du lancement ; sans animation, le son n'a rien à accompagner. */
function OpeningRows() {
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
