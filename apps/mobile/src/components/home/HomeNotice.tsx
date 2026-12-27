import { useCallback } from "react";
import { Linking, StyleSheet } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreSession } from "@tentacle-tv/api-client";
import { setupDocUrl } from "@tentacle-tv/shared";
import type { HomePageState } from "@tentacle-tv/core/generated/HomePageState";
import { Button, Gutter, Message } from "@/kit";

interface HomeNoticeProps {
  kind: Exclude<HomePageState, "ready"> | "refused" | "signedOut";
  onRetry: () => void;
  busy: boolean;
}

/** L'accueil n'a rien à montrer : aucune bibliothèque remplie, ou personne au bout du fil. On le dit, avec une sortie. */
export function HomeNotice({ kind, onRetry, busy }: HomeNoticeProps) {
  const { t, i18n } = useTranslation();
  const admin = useCoreSession()?.isAdmin ?? false;
  const guide = useCallback(() => void Linking.openURL(setupDocUrl("addContent", i18n.language ?? "en")), [i18n.language]);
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
        {empty && admin ? <Button onPress={guide}>{t("common:emptyHomeGuide")}</Button> : null}
      </Message>
    </Gutter>
  );
}

const st = StyleSheet.create({ notice: { paddingTop: 24, paddingBottom: 40 } });
