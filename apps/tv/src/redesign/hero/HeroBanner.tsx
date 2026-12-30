import { memo, useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { usePreviewZoneHero } from "../cards/trailerPreviewPort";
import { FocusSection, type FocusSectionReveal } from "../focus/FocusSection";
import { FocusTarget } from "../focus/FocusTarget";
import { useRemoteHints } from "../remote/remoteHints";
import { HeroBannerArt } from "./HeroBannerArt";
import type { HeroModel } from "./heroTypes";
import { SceneArtwork } from "./SceneArtwork";
import { SCENE, SCENE_TARGET_HEIGHT } from "./sceneLayout";

/**
 * La SCÈNE de l'Accueil et de « Pour vous » (artefact « Mue TV », `.scene`) :
 * l'image du titre plein cadre sous un seul voile (`SceneArtwork`), son texte,
 * et la bande de la rotation au bas (`HeroBannerArt`).
 *
 * La navigation est celle de la bannière : UNE seule cible (tv-core
 * `hero/heroNav.ts`, d'après la Top Shelf d'Apple), la première section de la
 * page. Aucun bouton dedans : DROITE et GAUCHE tournent les titres (le port
 * les reçoit au-delà du bord ; GAUCHE retenu tant qu'il y a un titre avant),
 * BAS mène aux rangées. OK : la fiche, ou la demande hors bibliothèque ; OK
 * maintenu : le grand panneau (`onPress`, `onLongPress` — l'intégration les
 * tient de tv-core `cardPress` / `cardHold`). La vignette encadrée dit le
 * titre visé : elle ne se focalise pas, elle suit.
 *
 * Focalisée, elle le dit à la scène de sa page (`usePreviewZoneHero`) : sa
 * bande-annonce se joue DERRIÈRE l'image, qui s'efface.
 * Sa clé de focus est celle du titre (`hero.primary.focusKey`, l'entrée de
 * l'Accueil) ; sa section, `section:hero`. L'image est SOUS la cible, qui
 * commence au retrait du contenu : jamais sous le rail.
 */
const HERO_REVEAL: FocusSectionReveal = { mode: "start" };

export const HeroBanner = memo(function HeroBanner({ hero, okHint, onPress, onLongPress }: {
  hero: HeroModel;
  /** Ce que fait OK (« OK : ouvrir la fiche », « OK : demander ») ; défaut : la fiche. */
  okHint?: string;
  onPress?: () => void;
  onLongPress?: () => void;
}) {
  const { t } = useTranslation("cards");
  const hints = useRemoteHints();
  const [focused, setFocused] = useState(false);
  usePreviewZoneHero(focused);
  const onFocusChange = useCallback((on: boolean) => setFocused(on), []);
  return (
    <FocusSection focusKey="section:hero" reveal={HERO_REVEAL} style={styles.section}>
      <SceneArtwork />
      <View style={styles.frame}>
        <FocusTarget
          focusKey={hero.primary.focusKey}
          form="card"
          onPress={onPress}
          onLongPress={onLongPress}
          onFocusChange={onFocusChange}
          accessibilityLabel={hero.title}
          style={StyleSheet.absoluteFill}
        >
          {(on) => <HeroBannerArt hero={hero} focused={on} okHint={okHint ?? t("okOpenDetails")} holdHint={t(hints.holdForOptions)} />}
        </FocusTarget>
      </View>
    </FocusSection>
  );
});

const styles = StyleSheet.create({
  section: { height: SCENE.height + SCENE.gap },
  frame: { position: "absolute", left: SCENE.left, top: SCENE.targetTop, width: SCENE.targetWidth, height: SCENE_TARGET_HEIGHT },
});
