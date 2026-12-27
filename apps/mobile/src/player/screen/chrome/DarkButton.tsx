import { StyleSheet } from "react-native";
import { Button, type ButtonProps } from "@/kit";
import { GRAPHITE_FILL } from "../screenTokens";

/** Le geste second d'une page du lecteur : du graphite, à côté du bouton blanc. */
export function DarkButton({ style, ...props }: Omit<ButtonProps, "kind">) {
  return <Button {...props} kind="quiet" style={[st.dark, style]} />;
}

const st = StyleSheet.create({ dark: { backgroundColor: GRAPHITE_FILL } });
