import { useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn, FadeOut } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useStoredUser } from "@/auth/useStoredUser";
import { Button, Gutter, Message, SkinProvider, TextLink, useSkin } from "@/kit";
import { TIME } from "@/kit/motion";
import { sayIfStill } from "../home/StatePanel";
import { useKeepingHere } from "../rights/useOfflineOwner";
import { sessionPhotoExpired } from "../sessionPhoto";
import { useOfflineMode } from "../useOfflineMode";
import { useOfflineVeilActions } from "../useOfflineVeilActions";

/** La photo peut expirer pendant l'usage : on la relit sans attendre une navigation. */
const RECHECK_MS = 60_000;

/**
 * La garde de session hors ligne : passé trente jours sans contact avec le serveur, le compte ne peut plus être tenu pour
 * valide, et cette page couvre le hors ligne. Elle s'en va d'elle-même au retour en ligne ; les titres et la base ne
 * bougent jamais. Une connexion qui ne garde rien n'a rien à protéger.
 */
export function ExpiredGate() {
  const keeping = useKeepingHere();
  const offline = useOfflineMode() && keeping;
  const userId = useStoredUser()?.Id ?? null;
  const [expired, setExpired] = useState(false);
  useEffect(() => {
    if (!offline || !userId) {
      setExpired(false);
      return;
    }
    let left = false;
    const check = (): void => {
      // La base ne répond pas : rien ne prouve que le compte ne vaut plus.
      void sessionPhotoExpired().catch(() => false).then((over) => {
        if (!left) setExpired(over);
      });
    };
    check();
    const timer = setInterval(check, RECHECK_MS);
    return () => {
      left = true;
      clearInterval(timer);
    };
  }, [offline, userId]);
  if (!offline || !expired) return null;
  return <SkinProvider><Expired /></SkinProvider>;
}

function Expired() {
  const { t } = useTranslation(["offline", "downloads", "common"]);
  const { styles } = useSkin();
  const { isChecking, retry, handleLogout } = useOfflineVeilActions();
  return (
    <Animated.View entering={FadeIn.duration(TIME.tab)} exiting={FadeOut.duration(TIME.tab)} accessibilityViewIsModal style={[StyleSheet.absoluteFill, st.over, styles.fill.bg]}>
      <Gutter>
        <Message art="sad" title={t("downloads:sessionExpiredTitle")} text={t("offline:sessionExpiredMessage")}>
          <Button kind="action" wide busy={isChecking} icon="arrow_clockwise-bold" onPress={() => void retry().then(() => sayIfStill(t("offline:stillSilent")))}>{t("offline:retry")}</Button>
          <View style={st.exit}><TextLink label={t("common:offlineLogout")} onPress={handleLogout}>{t("common:offlineLogout")}</TextLink></View>
        </Message>
      </Gutter>
    </Animated.View>
  );
}

const st = StyleSheet.create({
  over: { justifyContent: "center", zIndex: 999 },
  exit: { alignItems: "center", marginTop: 10 },
});
