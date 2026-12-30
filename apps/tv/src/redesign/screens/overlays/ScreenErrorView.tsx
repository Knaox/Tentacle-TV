import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { SCREEN_ERROR_FOCUS } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { NEUTRAL_SKIN } from "../../skin/skin";
import { SkinProvider, useSkinColors } from "../../skin/SkinProvider";
import { STATE_BARE_INSET, StatePage } from "../../state/StatePage";

/**
 * Ce qu'on montre à la place d'un écran qui n'a pas pu s'afficher (la
 * frontière d'erreur de chaque écran) : la mascotte en larmes, ce qui s'est
 * passé, « Réessayer » (l'écran est remonté) et « Retour » — l'écran d'avant,
 * ou l'accueil quand rien ne précède. Pas de barre : la page tient seule.
 *
 * Les textes viennent de `common` (`tvScreenErrorTitle`, `tvScreenErrorText`,
 * partagés avec webOS). Clés : `screenError:retry`, `screenError:back`.
 */
export interface ScreenErrorViewProps {
  onRetry?: () => void;
  /** Absent : aucun écran où revenir (l'accueil lui-même, la racine de l'app). */
  onBack?: () => void;
}

export const ScreenErrorView = memo(function ScreenErrorView({ onRetry, onBack }: ScreenErrorViewProps) {
  const { t } = useTranslation("common");
  const { bg } = useSkinColors(NEUTRAL_SKIN);
  return (
    <View style={[styles.root, { backgroundColor: bg }]}>
      <SkinProvider skin={NEUTRAL_SKIN}>
        <StatePage title={t("tvScreenErrorTitle")} note={t("tvScreenErrorText")} crying inset={STATE_BARE_INSET}>
          <PillButton variant="primary" icon="refresh" label={t("retry")} focusKey={SCREEN_ERROR_FOCUS.entry} onPress={onRetry} />
          {onBack ? <PillButton label={t("back")} focusKey={SCREEN_ERROR_FOCUS.back} onPress={onBack} /> : null}
        </StatePage>
      </SkinProvider>
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
});
