import { memo } from "react";
import { useTranslation } from "react-i18next";
import { Button, Panel, Row, TextLink } from "@/kit";
import { toast } from "@/kit/shell";
import { isOfflineMode, setManualOffline } from "../connectivityStore";
import { useConnectivity } from "../useConnectivity";
import { useProbeRetry } from "../useProbeRetry";

/**
 * Où en est la connexion, dans la page. Coupé à la main : repasser en ligne est à un geste, dit plus fort quand le serveur
 * répond. Coupé malgré soi : la cause, et un essai. En ligne : rien.
 */
export const StatePanel = memo(function StatePanel() {
  const { t } = useTranslation(["offline", "downloads", "errors"]);
  const { state, reachable, copy } = useConnectivity();
  if (state === "offline-manual") {
    return (
      <Panel>
        <Row
          icon={reachable ? "wifi_high-regular" : "wifi_slash-regular"} title={t(reachable ? "offline:serverReachableTitle" : "downloads:offlineManualEnabled")} plain
          note={reachable ? undefined : t("offline:offlineOnlyDevice")}
          right={<TextLink tone="key" onPress={() => setManualOffline(false)}>{t("offline:backOnline")}</TextLink>}
        />
      </Panel>
    );
  }
  if (state !== "offline-auto") return null;
  return (
    <Panel>
      <Row icon="cloud_slash-regular" title={t(copy?.titleKey ?? "offline:switchedOfflineTitle")} note={t(copy?.hintKey ?? "offline:switchedOfflineHint")} right={<RetryButton />} />
    </Panel>
  );
});

/** « Réessayer » : le moteur sonde, borné ; toujours rien, on le dit. */
export function RetryButton() {
  const { t } = useTranslation("offline");
  const { isChecking, retry } = useProbeRetry();
  return <Button size="small" busy={isChecking} onPress={() => void retry().then(() => sayIfStill(t("stillSilent")))}>{t("retry")}</Button>;
}

export function sayIfStill(text: string): void {
  if (isOfflineMode()) toast({ text, icon: "wifi_slash-regular" });
}
