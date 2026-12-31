import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { FocusSection, type FocusSectionReveal } from "../focus/FocusSection";
import { PassedSection, useSectionFocus } from "../openRow/pageSections";
import type { HeroModel } from "./heroTypes";
import { SceneArtwork } from "./SceneArtwork";
import { SCENE, useStripTile } from "./sceneLayout";
import { SceneStrip } from "./SceneStrip";
import { SceneText } from "./SceneText";

/**
 * La SCÈNE de l'Accueil et de « Pour vous » (artefact « Mue TV », `.scene`) :
 * l'image du titre plein cadre sous un seul voile, son texte, et la bande qui la
 * commande, vignette par vignette. Rien ne tourne seul.
 *
 * Elle est la première section de la page (`section:hero`, rang 0) : la page
 * revient en haut quand le focus y entre. Dans l'artefact, aucune bande-annonce
 * ne s'y joue : elles se jouent dans les cartes des rangées.
 */
const REVEAL: FocusSectionReveal = { mode: "start" };
/** Le rang de la scène parmi les sections de la page ; les rangées suivent. */
export const SCENE_RANK = 0;

export const HeroScene = memo(function HeroScene({ hero, onPress, onLongPress }: {
  hero: HeroModel;
  /** OK sur une vignette. */
  onPress?: (index: number) => void;
  onLongPress?: (index: number) => void;
}) {
  const onFocus = useSectionFocus(SCENE_RANK);
  const tile = useStripTile();
  return (
    <FocusSection focusKey="section:hero" reveal={REVEAL} rowReveal style={styles.section}>
      <SceneArtwork rank={SCENE_RANK} />
      {/* Le texte et la bande s'effacent chacun de son côté : jamais un fondu de la largeur de l'écran. */}
      <View style={styles.content}>
        <View pointerEvents="none"><PassedSection rank={SCENE_RANK}><SceneText hero={hero} /></PassedSection></View>
        <PassedSection rank={SCENE_RANK}>
          <SceneStrip key={tile.visible} tile={tile} items={hero.strip} shown={hero.index} onPress={onPress} onLongPress={onLongPress} onFocus={onFocus} />
        </PassedSection>
      </View>
    </FocusSection>
  );
});

const styles = StyleSheet.create({
  section: { height: SCENE.height + SCENE.gap },
  content: { height: SCENE.height, paddingLeft: SCENE.left, justifyContent: "flex-end", gap: SCENE.stripGap },
});
