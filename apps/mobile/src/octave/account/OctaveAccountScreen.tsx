/**
 * Octave (mobile) — LA PAGE du compte et des réglages d'Octave, ouverte par le visage en tête des racines (`/octave/account`, et
 * `/octave/settings`, la même) : qui écoute, l'apparence, la lecture, le hors ligne, le démarrage, la langue. Hors ligne, le retour du
 * réseau passe en tête : c'est ce qu'on vient y chercher. Grand écran : deux colonnes.
 */
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { GiantTitle, useContentWidth } from "@/kit";
import { PageHead } from "@/kit/shell";
import { READING } from "@/me/parts/Page";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useOctavePageScroll } from "../layout/useOctavePageScroll";
import { useOctaveHere } from "../mode/octaveHere";
import { MusicPage, MusicScroll } from "../pages/ui/MusicPage";
import type { OctaveScreenProps } from "../registry/octaveRegistryTypes";
import { LanguageSettings } from "../settings/view/LanguageSettings";
import { LooksSettings, OfflineSettings, PlaybackSettings, StartSettings } from "../settings/view/MusicSettings";
import { AccountProfile } from "./AccountProfile";

/** Au-delà, deux colonnes. */
const TWO_COLUMNS = 820;

export function OctaveAccountScreen(_props: OctaveScreenProps) {
  const { t } = useTranslation("octaveShell");
  const page = useOctavePageScroll();
  return (
    <MusicPage>
      <MusicScroll page={page}>
        <GiantTitle size="page" max={46}>{t("settings.title")}</GiantTitle>
        <Settings />
      </MusicScroll>
      <PageHead title={t("settings.title")} scrollY={page.scrollY} />
    </MusicPage>
  );
}

function Settings() {
  const width = useContentWidth();
  const { available } = useOctaveHere();
  const offline = useOfflineMode();
  if (!available) return null;
  const listen = <>{offline ? <OfflineSettings /> : null}<PlaybackSettings />{offline ? null : <OfflineSettings />}</>;
  if (width < TWO_COLUMNS) return <View style={st.column}><AccountProfile />{listen}<LooksSettings /><StartSettings /><LanguageSettings /></View>;
  return (
    <View style={st.columns}>
      <View style={st.half}><AccountProfile /><LooksSettings /><LanguageSettings /></View>
      <View style={st.half}>{listen}<StartSettings /></View>
    </View>
  );
}

const st = StyleSheet.create({
  column: { width: "100%", maxWidth: READING },
  columns: { flexDirection: "row", alignItems: "flex-start", gap: 28 },
  half: { flex: 1, minWidth: 0 },
});
