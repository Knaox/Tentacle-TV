import { memo, useCallback, useEffect } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue, withSequence, withTiming } from "react-native-reanimated";
import { Image } from "expo-image";
import type { AvatarCharacter } from "@tentacle-tv/core/generated/AvatarCharacter";
import { Press, Ring } from "@/kit";
import { AVATAR_THUMBS } from "../avatarAssets.generated";
import { motionOf, restOf } from "./temperamentMotion";

interface AvatarTileProps {
  avatar: AvatarCharacter;
  name: string;
  hint: string;
  size: number;
  /** Désigné : cerclé, et montré en grand. */
  on: boolean;
  disabled: boolean;
  onPress: (id: string) => void;
}

/** Un personnage de la troupe. Le toucher le désigne, et il bouge une fois selon son tempérament ; le toucher encore le prend. */
export const AvatarTile = memo(function AvatarTile({ avatar, name, hint, size, on, disabled, onPress }: AvatarTileProps) {
  const still = useReducedMotion();
  const motion = motionOf(avatar.temperament);
  const at = useSharedValue(restOf(motion.property));
  useEffect(() => {
    if (on && !still) at.value = withSequence(...motion.values.map((value) => withTiming(value, { duration: motion.stepMs })));
  }, [on, still, motion, at]);
  const moving = useAnimatedStyle(() => {
    switch (motion.property) {
      case "translateX": return { transform: [{ translateX: at.value }] };
      case "translateY": return { transform: [{ translateY: at.value }] };
      case "rotateDeg": return { transform: [{ rotate: `${at.value}deg` }] };
      case "scale": return { transform: [{ scale: at.value }] };
    }
  });
  const press = useCallback(() => onPress(avatar.id), [onPress, avatar.id]);
  return (
    <Press testID={`avatar-${avatar.id}`} label={name} hint={hint} state={{ selected: on }} disabled={disabled} scale={0.93} onPress={press}>
      <Animated.View style={[{ width: size, height: size }, moving]}>
        <View style={[st.round, { borderRadius: size / 2, backgroundColor: avatar.tone }]}>
          <Image source={AVATAR_THUMBS[avatar.id]} recyclingKey={avatar.id} style={StyleSheet.absoluteFill} contentFit="cover" transition={still ? 0 : 120} accessible={false} />
        </View>
        {on ? <Ring radius={size / 2} /> : null}
      </Animated.View>
    </Press>
  );
});

const st = StyleSheet.create({
  round: { ...StyleSheet.absoluteFillObject, overflow: "hidden" },
});
