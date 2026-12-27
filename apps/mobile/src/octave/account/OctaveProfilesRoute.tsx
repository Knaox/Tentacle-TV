/**
 * Octave (mobile) — « Gérer les profils » DANS Octave (`/octave/profiles`) : la page Famille de Tentacle, dans la page du mode. Rien à
 * y faire (serveur sans Famille, compte sans famille ni invitation) : retour au compte.
 */
import { useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import { FamilyBody } from "@/family/page/FamilyPane";
import { GiantTitle, Txt } from "@/kit";
import { PageHead } from "@/kit/shell";
import { useOctavePageScroll } from "../layout/useOctavePageScroll";
import { MusicPage, MusicScroll } from "../pages/ui/MusicPage";
import type { OctaveScreenProps } from "../registry/octaveRegistryTypes";

export function OctaveProfilesRoute(_props: OctaveScreenProps) {
  const { t } = useTranslation("octaveShell");
  const router = useRouter();
  const page = useOctavePageScroll();
  const gone = useCallback(() => {
    if (router.canGoBack()) router.back();
    else router.replace(octavePaths.account as Href);
  }, [router]);
  return (
    <MusicPage>
      <MusicScroll page={page}>
        <GiantTitle size="page" max={46}>{t("profiles.title")}</GiantTitle>
        <Txt tone="ink2" style={st.lead}>{t("profiles.lead")}</Txt>
        <View style={st.column}><FamilyBody onGone={gone} /></View>
      </MusicScroll>
      <PageHead title={t("profiles.title")} scrollY={page.scrollY} />
    </MusicPage>
  );
}

const st = StyleSheet.create({
  lead: { marginTop: 8, marginBottom: 18, maxWidth: 560 },
  column: { width: "100%", maxWidth: 720 },
});
