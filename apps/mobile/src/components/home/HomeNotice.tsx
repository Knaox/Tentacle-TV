import { useCallback } from "react";
import { Linking, StyleSheet } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreSession } from "@tentacle-tv/api-client";
import type { HomePageState } from "@tentacle-tv/core/generated/HomePageState";
import { Button, Gutter, Message } from "@/kit";

interface HomeNoticeProps {
  kind: Exclude<HomePageState, "ready"> | "refused" | "signedOut";
  onRetry: () => void;
  busy: boolean;
  /** La page qui dit comment remplir ses bibliothèques. */
  guideUrl: string | null;
}

/** L'accueil n'a rien à montrer : aucune bibliothèque remplie, ou personne au bout du fil. On le dit, avec une sortie. */
export function HomeNotice({ kind, onRetry, busy, guideUrl }: HomeNoticeProps) {
  const { t } = useTranslation();
  const admin = useCoreSession()?.isAdmin ?? false;
  const guide = useCallback(() => { if (guideUrl) void Linking.openURL(guideUrl); }, [guideUrl]);
  const router = useRouter();
  const empty = kind === "emptyLibraries";
  // La séance est perdue : ni « réessayer », ni un mot de développeur. On se reconnecte.
  if (kind === "signedOut") {
    return (
      <Gutter style={st.notice}>
        <Message art="sad" title={t("errors:reasonSessionExpired")} text={t("errors:hintSessionExpired")}>
          <Button kind="action" onPress={() => router.replace("/(auth)/login")}>{t("errors:actionSignIn")}</Button>
        </Message>
      </Gutter>
    );
  }
  return (
    <Gutter style={st.notice}>
      <Message
        art={empty ? "mascot" : "sad"}
        title={t(empty ? "common:emptyHomeTitle" : "homeMobile:unavailableTitle")}
        text={t(empty ? (admin ? "common:emptyHomeAdminHint" : "common:emptyHomeHint") : "homeMobile:unavailableText")}
      >
        <Button kind="action" busy={busy} onPress={onRetry}>{t(empty ? "common:emptyHomeRefresh" : "common:retry")}</Button>
        {empty && admin && guideUrl ? <Button onPress={guide}>{t("common:emptyHomeGuide")}</Button> : null}
      </Message>
    </Gutter>
  );
}

const st = StyleSheet.create({ notice: { paddingTop: 24, paddingBottom: 40 } });
