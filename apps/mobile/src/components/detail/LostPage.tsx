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
}

/** PERDU EN MER : une page qui n'existe pas ou plus, un titre retiré. Avec `onRetry`, rien n'a répondu. Toujours une sortie. */
export const LostPage = memo(function LostPage({ onRetry }: LostPageProps) {
  const { t } = useTranslation("titleMobile");
  const router = useRouter();
  const { canGoBack, back } = useScreenBack();
  const top = useSafeAreaInsets().top;
  const home = () => router.replace("/");
  return (
    <SkinProvider>
      <ScreenScroll contentContainerStyle={st.page}>
        <Gutter style={{ paddingTop: top + 24 }}>
          <Message art={onRetry ? "sad" : "mascot"} title={t(onRetry ? "downTitle" : "lost")} text={t(onRetry ? "downText" : "lostText")}>
            {onRetry ? <Button kind="action" icon="arrow_clockwise-bold" wide onPress={onRetry}>{t("retry")}</Button> : <Button kind="action" icon="house-fill" wide onPress={home}>{t("lostHome")}</Button>}
            {canGoBack ? <Button wide onPress={back}>{t("back")}</Button> : null}
          </Message>
        </Gutter>
        <View style={st.foot} />
      </ScreenScroll>
    </SkinProvider>
  );
});

const st = StyleSheet.create({ page: { flexGrow: 1, justifyContent: "center" }, foot: { height: 40 } });
