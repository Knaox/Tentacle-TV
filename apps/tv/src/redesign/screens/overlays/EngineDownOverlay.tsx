import { memo } from "react";
import { StyleSheet, Text } from "react-native";
import { useTranslation } from "react-i18next";
import { ENGINE_DOWN } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { useSkin } from "../../skin/SkinProvider";
import { STATE_BARE_INSET, StatePage } from "../../state/StatePage";
import { fonts } from "../../theme/tokens";
import { BlockingPage } from "./BlockingPage";

/**
 * Le moteur de l'app n'a pas démarré : rien ne marche sans lui, rien n'est perdu. La page des pannes (`OfflineOverlay`), avec
 * ses mots à elle, un seul geste — réessayer — et le code que le support demandera. Tout ce qui se lit ici vient de l'app.
 *
 * Clés de focus : `engine:retry`, seule cible ; groupe `engine:panel`.
 */
export interface EngineDownOverlayProps {
  /** Pourquoi : `storage`, `thread`, `invalid_config`, `unknown`, `absent`. */
  cause: string;
  retrying?: boolean;
  onRetry?: () => void;
}

export const EngineDownOverlay = memo(function EngineDownOverlay({ cause, retrying = false, onRetry }: EngineDownOverlayProps) {
  const { t } = useTranslation(["common", "errors"]);
  return (
    <BlockingPage focusKey={ENGINE_DOWN.group}>
      <StatePage title={t("errors:engineTitle")} note={t("errors:tvEngineText")} crying inset={STATE_BARE_INSET} footer={<Code cause={cause} />}>
        <PillButton variant="primary" icon="refresh" label={retrying ? t("retrying") : t("retry")} focusKey={ENGINE_DOWN.retry} onPress={retrying ? undefined : onRetry} />
      </StatePage>
    </BlockingPage>
  );
});

function Code({ cause }: { cause: string }) {
  const { t } = useTranslation("errors");
  const skin = useSkin();
  return <Text style={[styles.code, { color: skin.ink3 }]}>{t("supportCode", { code: `engine/${cause}` })}</Text>;
}

const styles = StyleSheet.create({
  code: { ...fonts.medium, fontSize: 24, lineHeight: 32 },
});
