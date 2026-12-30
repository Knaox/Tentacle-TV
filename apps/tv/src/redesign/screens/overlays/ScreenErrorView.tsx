import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { TV_STAGE } from "@tentacle-tv/theme";
import { SCREEN_ERROR_FOCUS } from "@tentacle-tv/tv-core";
import { AmbientBackdrop } from "../../background/AmbientBackdrop";
import { NEUTRAL_PALETTE, type ArtworkPalette } from "../../color/artworkPalette";
import { BACK_BUTTON_SIZE, BACK_TOP, BackButton } from "../../controls/BackButton";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { STATE_BARE_INSET, StatePage } from "../../state/StatePage";
import { colors, text } from "../../theme/tokens";

/**
 * Ce qu'on montre à la place d'un écran qui n'a pas pu s'afficher (la
 * frontière d'erreur de chaque écran) : la mascotte en larmes, ce qui s'est
 * passé, Réessayer (l'écran est remonté) — et la croix Retour en haut à
 * gauche, absente sur un écran racine. Le détail technique s'écrit en petit :
 * c'est la seule trace qu'on puisse transmettre d'un incident survenu devant
 * la télévision.
 *
 * Les textes viennent de `common` (`tvScreenErrorTitle`, `tvScreenErrorText`,
 * partagés avec webOS) : fini l'anglais en dur de l'ancien `ErrorBoundary`.
 * La navigation survit à l'écran fautif : l'intégration la passe (`nav`).
 * Clés : `screenError:retry`, `screenError:back` ; groupe `screenError:top` —
 * la bande de la croix, sur toute la largeur du contenu.
 */

export interface ScreenErrorViewProps {
  nav?: NavRailProps;
  palette?: ArtworkPalette;
  /** « TypeError: … » (nom et message, tronqués). */
  detail?: string;
  /** Faux sur un écran racine : pas de croix. */
  canGoBack?: boolean;
  onRetry?: () => void;
  onBack?: () => void;
}

export const ScreenErrorView = memo(function ScreenErrorView({
  nav,
  palette = NEUTRAL_PALETTE,
  detail,
  canGoBack = true,
  onRetry,
  onBack,
}: ScreenErrorViewProps) {
  const { t } = useTranslation("common");
  return (
    <View style={styles.root}>
      <AmbientBackdrop palette={palette} />
      <StatePage
        title={t("tvScreenErrorTitle")}
        note={t("tvScreenErrorText")}
        crying
        inset={nav ? undefined : STATE_BARE_INSET}
        footer={detail ? <Text style={text.small} numberOfLines={2}>{detail.slice(0, 160)}</Text> : undefined}
      >
        <PillButton variant="primary" icon="refresh" label={t("retry")} focusKey={SCREEN_ERROR_FOCUS.entry} onPress={onRetry} />
      </StatePage>
      {canGoBack ? (
        <FocusGroup focusKey={SCREEN_ERROR_FOCUS.bar} style={[styles.backBar, { left: nav ? TV_STAGE.contentLeft : STATE_BARE_INSET }]}>
          <BackButton focusKey={SCREEN_ERROR_FOCUS.back} onPress={onBack} />
        </FocusGroup>
      ) : null}
      {nav ? <NavRail {...nav} /> : null}
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1, backgroundColor: colors.bgTop },
  // En haut à gauche du contenu, sur toute sa largeur : HAUT depuis le panneau y monte.
  backBar: {
    position: "absolute",
    top: 0,
    right: 0,
    height: BACK_TOP + BACK_BUTTON_SIZE,
    paddingTop: BACK_TOP,
    flexDirection: "row",
    alignItems: "flex-start",
  },
});
