import { memo, type ReactNode } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { SoftGradient, STAGE_SIZE } from "../../background/SoftGradient";
import { BACK_BUTTON_SIZE, BACK_TOP, BackButton } from "../../controls/BackButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { PoolLayerView, useLayerPool } from "../../motion/LayerStack";
import { useEntrance } from "../../motion/useMotion";
import { alpha } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { ProfilePortrait, type PortraitSubject } from "./ProfilePortrait";

/**
 * LA MISE EN PAGE À DEUX COLONNES des profils, du code PIN, de la photo et de
 * la famille : une liste à gauche, un portrait plein cadre à droite, fondu dans
 * la page par sa gauche. Le portrait suit ce que le focus désigne (`subject`) :
 * le nouveau paraît en fondu par-dessus l'ancien.
 *
 * Rien de focalisable ici, sauf la croix quand la page en a une (`DuoBack`).
 */

/** Où commence le texte d'une page sans barre, et le portrait d'en face. */
export const DUO_LEFT = 140;
export const DUO_WIDTH = 860;
export const PORTRAIT_WIDTH = 900;
/** Sous la croix, son libellé compris. */
export const DUO_TOP = 176;

/** Le cadre du portrait, fondu dans la page ; `item` change, le nouveau passe par-dessus (`render` : sa peinture). */
export function PortraitFrame<T>({ layerKey, item, render, children }: {
  /** L'identité de ce qui est peint. */
  layerKey: string;
  item: T;
  render: (item: T) => ReactNode;
  children?: ReactNode;
}) {
  const skin = useSkin();
  const layers = useLayerPool(layerKey, item, 3);
  const settled = useEntrance("settle");
  const settle = useAnimatedStyle(() => ({ transform: [{ scale: 1.07 - 0.07 * settled.value }] }));
  return (
    <View pointerEvents="box-none" style={styles.pane}>
      <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, settle]}>
        {layers.map((layer) => (
          <PoolLayerView key={layer.slot} present={layer.present} motion="imageIn">{render(layer.item)}</PoolLayerView>
        ))}
      </Animated.View>
      <SoftGradient
        width={PORTRAIT_WIDTH}
        height={STAGE_SIZE.height}
        colors={[skin.bg, alpha(skin.bg, 0.35), alpha(skin.bg, 0)]}
        locations={[0, 0.3, 0.52]}
        start={{ x: 0, y: 0.5 }}
        end={{ x: 1, y: 0.5 }}
      />
      {children}
    </View>
  );
}

const keyOf = (subject: PortraitSubject | null) =>
  subject ? [subject.id, subject.uri ?? subject.name, subject.color ?? ""].join("|") : "";

const paint = (subject: PortraitSubject | null) =>
  subject ? <ProfilePortrait subject={subject} width={PORTRAIT_WIDTH} height={STAGE_SIZE.height} /> : null;

export const DuoStage = memo(function DuoStage({ subject, width = DUO_WIDTH, centered = false, style, children }: {
  subject: PortraitSubject | null;
  /** La largeur de la colonne de gauche. */
  width?: number;
  /** La colonne centrée dans la hauteur (une page courte), sinon posée sous la croix. */
  centered?: boolean;
  style?: StyleProp<ViewStyle>;
  children: ReactNode;
}) {
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <PortraitFrame layerKey={keyOf(subject)} item={subject} render={paint} />
      <View pointerEvents="box-none" style={[styles.column, { width }, centered ? styles.centered : styles.top, style]}>{children}</View>
    </View>
  );
});

/** La croix, en haut à gauche, dans sa bande pleine largeur : HAUT depuis n'importe où y monte. */
export function DuoBack({ barKey, backKey, left = DUO_LEFT, onBack }: { barKey: string; backKey: string; left?: number; onBack?: () => void }) {
  return (
    <FocusGroup focusKey={barKey} style={[styles.backBar, { paddingLeft: left }]}>
      <BackButton focusKey={backKey} onPress={onBack} />
    </FocusGroup>
  );
}

const styles = StyleSheet.create({
  pane: { position: "absolute", right: 0, top: 0, width: PORTRAIT_WIDTH, height: STAGE_SIZE.height, overflow: "hidden" },
  column: { position: "absolute", left: DUO_LEFT, top: 0, bottom: 0 },
  top: { paddingTop: DUO_TOP },
  centered: { justifyContent: "center" },
  backBar: {
    position: "absolute",
    top: 0,
    left: 0,
    right: 0,
    height: BACK_TOP + BACK_BUTTON_SIZE,
    paddingTop: BACK_TOP,
    flexDirection: "row",
    alignItems: "flex-start",
  },
});
