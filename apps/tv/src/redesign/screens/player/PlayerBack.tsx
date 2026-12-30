import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { BACK_BUTTON_SIZE, BACK_TOP, BackButton, type BackButtonProps } from "../../controls/BackButton";
import { PLAYER_EDGE } from "./playerLayout";
import { FLOATING } from "./surfaces";

/** La croix Retour à même l'image : seule en haut, sans voile, elle a son propre fond. */
export const PlayerBack = memo(function PlayerBack(props: BackButtonProps) {
  return (
    <View style={styles.back}>
      <BackButton {...props} />
    </View>
  );
});

const styles = StyleSheet.create({
  back: { position: "absolute", top: BACK_TOP, left: PLAYER_EDGE, borderRadius: BACK_BUTTON_SIZE / 2, backgroundColor: FLOATING },
});
