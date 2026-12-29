import { useState } from "react";
import { StyleSheet } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useCoreDoorState } from "@tentacle-tv/api-client";
import { Button, Gutter, Message, SkinProvider, Txt, useSkin } from "@/kit";
import { restartCore } from "./coreBoot";
import { isCoreLaunched } from "./coreLaunch";

/**
 * LE MOTEUR N'A PAS DÉMARRÉ : l'app n'a plus d'autre chemin, elle le dit au lieu de montrer des pages vides. Ni la session, ni
 * les réglages, ni les titres gardés ne sont touchés. Tout ce qui se lit ici vient de l'app, rien du moteur.
 *
 * Montée une fois le stockage relu. Un démarrage plus long que la patience (`CORE_START_TIMEOUT_MS`) finit par ouvrir la
 * porte : la page s'en va seule.
 */
export function EngineFailure() {
  const { status, failure } = useCoreDoorState();
  const [trying, setTrying] = useState(false);
  const down = status === "failed" || (status === "absent" && isCoreLaunched());
  if (!down && !trying) return null;
  const again = async () => {
    setTrying(true);
    await restartCore();
    setTrying(false);
  };
  return <SkinProvider><Down cause={failure ?? "absent"} busy={trying} onRetry={() => void again()} /></SkinProvider>;
}

function Down({ cause, busy, onRetry }: { cause: string; busy: boolean; onRetry: () => void }) {
  const { t } = useTranslation("errors");
  const { styles } = useSkin();
  return (
    <Animated.View accessibilityViewIsModal accessibilityLiveRegion="polite" style={[StyleSheet.absoluteFill, st.over, styles.fill.bg]}>
      <Gutter>
        <Message art="sad" title={t("engineTitle")} text={t("engineText")}>
          <Button kind="action" wide busy={busy} icon="arrow_clockwise-bold" onPress={onRetry}>{t("actionRetry")}</Button>
          <Txt kind="note" tone="ink3" style={st.code}>{t("supportCode", { code: `engine/${cause}` })}</Txt>
        </Message>
      </Gutter>
    </Animated.View>
  );
}

const st = StyleSheet.create({
  over: { justifyContent: "center", zIndex: 1100, elevation: 1100 },
  code: { textAlign: "center", marginTop: 14 },
});
