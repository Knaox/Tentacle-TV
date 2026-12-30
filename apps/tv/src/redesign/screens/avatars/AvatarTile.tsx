import { memo, useCallback } from "react";
import { ActivityIndicator, Image, StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { FocusFrame } from "../../focus/FocusFrame";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { Icon } from "../../icons/Icon";
import { pressScale, usePressProgress } from "../../motion/pressProgress";
import { CornerCover } from "../../render/CornerCover";
import { focusScale } from "../../render/focusScale";
import { useSkin } from "../../skin/SkinProvider";
import { colors, scrim } from "../../theme/tokens";
import type { AvatarGalleryCharacter } from "./avatarGalleryTypes";

/** Le côté d'une tuile au repos. */
const AVATAR_TILE = 148;
const RADIUS = 34;
const LIFT = focusScale(TV_STAGE.focus.cardScale) - 1;
const BADGE = 42;

/** Ce que la tuile montre de l'envoi qui la concerne. */
export type AvatarTileState = "idle" | "sending" | "done" | "failed";

/**
 * Un personnage de la grille : son carré imprimé — la couleur de son fond
 * d'abord, l'image par-dessus. Au focus : le cadre blanc. Pendant l'envoi, un
 * voile et l'anneau d'attente ; fait, la coche ; en échec, l'alerte.
 */
export const AvatarTile = memo(function AvatarTile({ character, focusKey, label, state, onPick, onFocusChange }: {
  character: AvatarGalleryCharacter;
  focusKey: string;
  /** Le nom du personnage, pour l'accessibilité. */
  label: string;
  state: AvatarTileState;
  onPick?: (id: string) => void;
  onFocusChange?: (id: string, focused: boolean) => void;
}) {
  const { id } = character;
  const press = useCallback(() => onPick?.(id), [onPick, id]);
  const focus = useCallback((focused: boolean) => onFocusChange?.(id, focused), [onFocusChange, id]);
  return (
    <FocusTarget focusKey={focusKey} onPress={onPick ? press : undefined} onFocusChange={focus} accessibilityLabel={label}>
      {(focused) => <Body character={character} focused={focused} state={state} />}
    </FocusTarget>
  );
});

function Body({ character, focused, state }: { character: AvatarGalleryCharacter; focused: boolean; state: AvatarTileState }) {
  const p = useFocusProgress(focused);
  const press = usePressProgress();
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: (1 + LIFT * p.value) * pressScale(press ? press.value : 0) }] }));
  const skin = useSkin();
  const done = state === "done";
  return (
    <Animated.View style={[styles.tile, lift]}>
      <View style={[styles.square, { backgroundColor: character.tone }]}>
        <Image source={character.thumb} style={styles.image} fadeDuration={0} />
        {state === "sending" ? (
          <View style={[StyleSheet.absoluteFill, styles.veil]}>
            <ActivityIndicator size="large" color="#fff" />
          </View>
        ) : null}
        <CornerCover radius={RADIUS} color={skin.bg} />
      </View>
      {done || state === "failed" ? (
        <View style={[styles.badge, { backgroundColor: done ? skin.key : skin.bg2 }]}>
          <Icon name={done ? "check" : "alert"} size={26} color={done ? skin.onKey : colors.warningFg} />
        </View>
      ) : null}
      <FocusFrame radius={RADIUS} progress={p} />
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  tile: { width: AVATAR_TILE, height: AVATAR_TILE },
  // Un rognage droit, sans arrondi : les coins sont peints. Vingt-cinq tuiles arrondies demandaient autant de surfaces au rendu.
  square: { width: AVATAR_TILE, height: AVATAR_TILE, overflow: "hidden" },
  image: { width: "100%", height: "100%" },
  veil: { alignItems: "center", justifyContent: "center", backgroundColor: scrim(0.5) },
  badge: {
    position: "absolute",
    right: -4,
    bottom: -4,
    width: BADGE,
    height: BADGE,
    borderRadius: BADGE / 2,
    borderCurve: "circular",
    alignItems: "center",
    justifyContent: "center",
  },
});
