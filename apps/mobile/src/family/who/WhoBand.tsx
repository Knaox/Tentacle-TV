import { memo, useCallback, useMemo, useState, type ReactNode } from "react";
import { StyleSheet, View, type LayoutChangeEvent } from "react-native";
import type { WhoTile } from "@tentacle-tv/core/generated/WhoTile";
import { Press } from "@/kit";
import { Portrait } from "./Portrait";
import { useWhoWords } from "./whoWords";

interface WhoBandProps {
  tile: WhoTile;
  focus: { x: number; y: number };
  /** De combien l'initiale d'un profil sans photo s'écarte du nom, vers la droite. */
  aside: number;
  disabled: boolean;
  onPick: (tile: WhoTile) => void;
  children: ReactNode;
}

/** Un profil : toute sa bande répond. L'image ne se tasse pas sous le doigt — ses bords montreraient un vide. */
export const WhoBand = memo(function WhoBand({ tile, focus, aside, disabled, onPick, children }: WhoBandProps) {
  const { label } = useWhoWords();
  const [room, setRoom] = useState(0);
  const measure = useCallback(({ nativeEvent: { layout } }: LayoutChangeEvent) => setRoom(Math.min(layout.width, layout.height)), []);
  const place = useMemo(() => (aside ? { transform: [{ translateX: aside }] } : undefined), [aside]);
  const pick = useCallback(() => onPick(tile), [onPick, tile]);
  return (
    <Press testID={`who-${tile.userId}`} label={label(tile)} state={{ selected: tile.current }} disabled={disabled} pales={false} scale={1} onPress={pick} style={StyleSheet.absoluteFill}>
      <View style={StyleSheet.absoluteFill} onLayout={measure}>
        {room > 0 ? <Portrait tile={tile} focus={focus} room={room} place={place} /> : null}
        {tile.locked ? <View style={[StyleSheet.absoluteFill, st.locked]} /> : null}
      </View>
      {children}
    </Press>
  );
});

const st = StyleSheet.create({
  locked: { backgroundColor: "rgba(12, 8, 18, 0.5)" },
});
