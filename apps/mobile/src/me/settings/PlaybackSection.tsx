/** LECTURE ET APPARENCE : d'abord ce qui suit le compte, puis ce qui ne vaut que sur cet appareil. */
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { Panel, Row } from "@/kit";
import { ScopeCaption } from "../parts/ScopeTag";
import { AccountPlayback } from "./AccountPlayback";
import { DevicePlayback, OpeningRows } from "./DevicePlayback";
import type { SectionProps } from "./SectionBody";
import { AdvancedNote } from "./AdvancedNote";

export function PlaybackSection({ here, has }: SectionProps) {
  const { t } = useTranslation("settingsMobile");
  const router = useRouter();
  return (
    <>
      <ScopeCaption first scope={here.entries.intros}>{t("playback.everywhere")}</ScopeCaption>
      <AccountPlayback has={has}>
        {has("mediaLanguages") ? <Row title={t("playback.mediaLanguages")} note={t("me.byLibrary")} onPress={() => router.push("/settings/media-languages")} /> : null}
      </AccountPlayback>
      <ScopeCaption scope="device">{t("playback.thisDevice")}</ScopeCaption>
      <DevicePlayback has={has} />
      {has("bootIntro") ? (
        <>
          <ScopeCaption>{t("boot.group")}</ScopeCaption>
          <Panel><OpeningRows /></Panel>
        </>
      ) : null}
      {has("advancedOnDesktop") ? <AdvancedNote /> : null}
    </>
  );
}
