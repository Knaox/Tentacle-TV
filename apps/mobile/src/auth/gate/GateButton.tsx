import { useContext } from "react";
import { View } from "react-native";
import { Button, type ButtonProps } from "@/kit";
import { GateButtonPlace } from "./useFormInReach";

/** LE bouton d'une porte : toute la largeur, en dégradé, et toujours visible au-dessus du clavier. */
export function GateButton(props: Omit<ButtonProps, "kind" | "wide">) {
  return (
    <View ref={useContext(GateButtonPlace)} collapsable={false}>
      <Button kind="action" wide {...props} />
    </View>
  );
}
