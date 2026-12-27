import { useEffect } from "react";
import { Redirect, useLocalSearchParams } from "expo-router";
import { useTranslation } from "react-i18next";
import { useKitSize } from "@/kit";
import { MePage } from "../parts/Page";
import { findSection, sectionsHere } from "../plan";
import { chooseSection } from "../selection";
import { useHere } from "../useHere";
import { SectionBody } from "./SectionBody";

/** Une page de réglages, sur un téléphone (`/profile/<page>`). Sur une tablette, elle s'ouvre à sa place dans « Moi ». */
export function SectionScreen() {
  const { section: wanted } = useLocalSearchParams<{ section: string }>();
  const { t } = useTranslation(["settingsMobile", "profile"]);
  const { pad } = useKitSize();
  const { here, has } = useHere();
  const section = findSection(wanted);
  useEffect(() => { if (pad && section) chooseSection(section.id); }, [pad, section]);
  // Une page que ce serveur, ce mode ou le hors ligne a vidée n'existe pas.
  if (pad || !section || (here && !sectionsHere(here.entries).includes(section))) return <Redirect href="/profile" />;
  return (
    <MePage title={t(section.label as "sections.account")}>
      {here ? <SectionBody id={section.id} here={here} has={has} /> : null}
    </MePage>
  );
}
