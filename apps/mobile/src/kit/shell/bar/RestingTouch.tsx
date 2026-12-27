/**
 * La barre revient d'en bas : le temps du trajet, ses pièces ne se touchent pas, elles passent. Un doigt posé là prend ce qui
 * y sera (`restingAt`). Sans React pendant le mouvement, et muet pour les lecteurs d'écran, qui ont la vraie barre.
 */
import { Pressable, StyleSheet } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";

interface RestingTouchProps {
  /** La barre est loin de sa place. */
  passing: SharedValue<boolean>;
  onTouch: (x: number, y: number) => void;
}

export function RestingTouch({ passing, onTouch }: RestingTouchProps) {
  // Barre descendue, la couche est déjà prête et la garde de `TabBar` l'arrête : au retour, elle prend le doigt dès le premier
  // rendu. Réveillée par le mouvement, elle perdait cinquante millisecondes, et l'onglet avec.
  const style = useAnimatedStyle(() => ({ pointerEvents: passing.value ? "auto" as const : "none" as const }));
  return (
    <Animated.View style={[StyleSheet.absoluteFill, style]} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
      <Pressable accessible={false} style={StyleSheet.absoluteFill} onPress={(event) => onTouch(event.nativeEvent.locationX, event.nativeEvent.locationY)} />
    </Animated.View>
  );
}
