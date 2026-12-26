import { memo, useCallback, useRef } from "react";
import { StyleSheet, type View } from "react-native";

import { Txt } from "../text/Txt";
import { useKitSize } from "../theme";
import type { FromPicture } from "./cards";
import { Face, type FaceProps } from "./Face";
import { Press } from "./Press";

export interface PersonCardProps {
  name: string;
  /** Le rôle, ou « Réalisation ». */
  note?: string;
  picture?: FaceProps["picture"];
  /** `person:<id>`. */
  origin?: string;
  onPress?: (from: FromPicture) => void;
  hint?: string;
}

/** Quelqu'un dans une rangée : un visage rond, son nom, son rôle. 92 points, 112 sur tablette. */
export const PersonCard = memo(function PersonCard({ name, note, picture, origin, onPress, hint }: PersonCardProps) {
  const { pad } = useKitSize();
  const size = pad ? 112 : 92;
  const face = useRef<View>(null);
  const open = useCallback(() => onPress?.(face), [onPress]);
  return (
    <Press ref={face} label={note ? `${name}, ${note}` : name} hint={hint} onPress={open} style={{ width: size }}>
      <Face picture={picture} name={name} size={size} origin={origin} />
      <Txt kind="card" center lines={2} style={st.name}>{name}</Txt>
      {note ? <Txt kind="cardNote" tone="ink3" center lines={2}>{note}</Txt> : null}
    </Press>
  );
});

const st = StyleSheet.create({ name: { marginTop: 8 } });
