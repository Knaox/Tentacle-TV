/**
 * Octave (mobile) — « Retester la connexion », tant que l'application est hors ligne (`retestRule.ts`) : une sonde forcée qui se
 * MONTRE, qui quitte le hors ligne choisi, et qui dit quand le serveur ne répond toujours pas.
 */
import { memo, useCallback, useState } from "react";
import { useTranslation } from "react-i18next";
import { Row } from "@/kit";
import { setManualOffline } from "@/offline/connectivityStore";
import { useConnectivity } from "@/offline/useConnectivity";
import { useProbeRetry } from "@/offline/useProbeRetry";
import { retestLine } from "../retestRule";

export const RetestConnectionRow = memo(function RetestConnectionRow() {
  const { t } = useTranslation("musicOffline");
  const { state } = useConnectivity();
  const { isChecking, retry } = useProbeRetry();
  const [tried, setTried] = useState(false);
  const line = retestLine(state, isChecking, tried);
  const onPress = useCallback(() => {
    // Hors ligne par choix : en sortir relance déjà la sonde ; l'essai visible la double sans attente de plus.
    if (state === "offline-manual") setManualOffline(false);
    void retry().finally(() => setTried(true));
  }, [retry, state]);
  if (line === "hidden") return null;
  return <Row title={t("retest.label")} note={t(`retest.${line}`)} busy={isChecking} plain onPress={onPress} />;
});
