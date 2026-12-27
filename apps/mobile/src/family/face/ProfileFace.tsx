import { memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import { LinearGradient } from "expo-linear-gradient";
import { Face, FaceInitial } from "@/kit";
import { faceSource } from "./faceSource";
import { useMyFace } from "./useMyFace";

interface ProfileFaceProps {
  name: string;
  photoUrl: string | null;
  /** Les deux teintes de sa couleur (`colorStops` du moteur) ; `null` : le gris de la peau. */
  stops?: readonly [string, string] | null;
  size?: number;
  radius?: number;
  selected?: boolean;
  origin?: string;
  style?: StyleProp<ViewStyle>;
}

/** Le visage d'un compte ou d'un profil : sa photo ; sans photo, son initiale sur SA couleur, la même qu'à « Qui regarde ? ». */
export const ProfileFace = memo(function ProfileFace({ name, photoUrl, stops, size = 40, radius = size / 2, selected, origin, style }: ProfileFaceProps) {
  if (photoUrl || !stops) return <Face name={name} picture={photoUrl ? faceSource(photoUrl) : null} size={size} radius={radius} selected={selected} origin={origin} style={style} />;
  return (
    <View style={style} accessible={false}>
      <LinearGradient colors={[stops[0], stops[1]]} start={{ x: 0, y: 0 }} end={{ x: 1, y: 1 }} style={[st.face, { width: size, height: size, borderRadius: radius }]}>
        <FaceInitial name={name} size={size} tone="onAction" />
      </LinearGradient>
    </View>
  );
});

/** Le visage de qui regarde en ce moment. */
export function MyFace({ size, radius, style }: Pick<ProfileFaceProps, "size" | "radius" | "style">) {
  const face = useMyFace();
  return <ProfileFace name={face?.name ?? ""} photoUrl={face?.photoUrl ?? null} stops={face?.colorStops} size={size} radius={radius} style={style} />;
}

const st = StyleSheet.create({
  face: { alignItems: "center", justifyContent: "center", overflow: "hidden" },
});
