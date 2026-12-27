import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { Button, Gutter, Message, SkinProvider } from "@/kit";
import { ScreenScroll, useScreenBack } from "@/kit/navigation";

interface LostPageProps {
  /** Le serveur n'a pas répondu : la page existe peut-être, elle se redemande. */
  onRetry?: () => void;
  /** Hors ligne, un titre que cet appareil n'a pas : l'accueil montre ceux qui y sont. */
  notHere?: boolean;
}

/** PERDU EN MER : une page qui n'existe pas ou plus, un titre retiré, ou resté sur le serveur. Avec `onRetry`, rien n'a répondu. Toujours une sortie. */
export const LostPage = memo(function LostPage({ onRetry, notHere }: LostPageProps) {
  const { t } = useTranslation("titleMobile");
  const router = useRouter();
  const { canGoBack, back } = useScreenBack();
  const top = useSafeAreaInsets().top;
  const home = () => router.replace("/");
  return (
    <SkinProvider>
      <ScreenScroll contentContainerStyle={st.page}>
        <Gutter style={{ paddingTop: top + 24 }}>
          <Message art={onRetry || notHere ? "sad" : "mascot"} title={t(notHere ? "notHereTitle" : onRetry ? "downTitle" : "lost")} text={t(notHere ? "notHereText" : onRetry ? "downText" : "lostText")}>
            {notHere ? <Button kind="action" icon="device_mobile-regular" wide onPress={home}>{t("notHereHome")}</Button> : null}
            {onRetry ? <Button kind={notHere ? "plain" : "action"} icon="arrow_clockwise-bold" wide onPress={onRetry}>{t("retry")}</Button> : null}
            {onRetry || notHere ? null : <Button kind="action" icon="house-fill" wide onPress={home}>{t("lostHome")}</Button>}
            {canGoBack ? <Button wide onPress={back}>{t("back")}</Button> : null}
          </Message>
        </Gutter>
        <View style={st.foot} />
      </ScreenScroll>
    </SkinProvider>
  );
});

const st = StyleSheet.create({ page: { flexGrow: 1, justifyContent: "center" }, foot: { height: 40 } });
