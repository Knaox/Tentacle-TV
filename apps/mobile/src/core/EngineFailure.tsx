import { useEffect, useRef, useState } from "react";
import { StyleSheet } from "react-native";
import Animated from "react-native-reanimated";
import { reloadAppAsync } from "expo";
import { useTranslation } from "react-i18next";
import { useCoreDoorState } from "@tentacle-tv/api-client";
import { Button, Gutter, Message, SkinProvider, Txt, useSkin } from "@/kit";
import { isCoreLaunched } from "./coreLaunch";

/** Si l'app ne se relance pas, son bouton se rend. */
const RELOAD_PATIENCE_MS = 8_000;

const relaunch = (): void => void reloadAppAsync("moteur").catch(() => undefined);

/**
 * LE MOTEUR N'A PAS DÉMARRÉ : l'app n'a plus d'autre chemin, elle le dit au lieu de montrer des pages vides. Ni la session, ni
 * les réglages, ni les titres gardés ne sont touchés. Tout ce qui se lit ici vient de l'app, rien du moteur.
 *
 * « Réessayer » relance l'app entière : la session, la musique, les réglages l'ont demandé une fois, au lancement, et ne le
 * redemanderaient pas. Pareil s'il démarre enfin, plus lent que la patience (`CORE_START_TIMEOUT_MS`).
 */
export function EngineFailure() {
  const { status, failure } = useCoreDoorState();
  const [busy, setBusy] = useState(false);
  const failed = useRef<string | null>(null);
  const down = status === "failed" || (status === "absent" && isCoreLaunched());
  if (down) failed.current = failure ?? "absent";
  const late = status === "ready" && failed.current !== null;
  useEffect(() => { if (late) relaunch(); }, [late]);
  useEffect(() => {
    if (!busy) return undefined;
    const timer = setTimeout(() => setBusy(false), RELOAD_PATIENCE_MS);
    return () => clearTimeout(timer);
  }, [busy]);
  if (!down && !late) return null;
  return <SkinProvider><Down cause={failed.current ?? "absent"} busy={busy || late} onRetry={() => { setBusy(true); relaunch(); }} /></SkinProvider>;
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
