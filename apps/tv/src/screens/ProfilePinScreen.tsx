import { useState } from "react";
import type { NativeStackScreenProps } from "@react-navigation/native-stack";
import { useTentacleConfig } from "@tentacle-tv/api-client";
import { directDeviceMode } from "@tentacle-tv/tv-core";
import type { RootStackParamList } from "../navigation/types";
import { ProfilePinRedesign } from "../redesignWiring/profiles/ProfilePinRedesign";
import { useDirectOwnPin } from "../redesignWiring/profiles/useDirectOwnPin";
import { useFamilyOwnPin } from "../redesignWiring/profiles/useFamilyOwnPin";

type Props = NativeStackScreenProps<RootStackParamList, "ProfilePin">;

/** SON code PIN, depuis Réglages › Compte : jugé par le serveur (Famille), ou par le moteur sans serveur Tentacle. */
export function ProfilePinScreen(props: Props) {
  const { storage } = useTentacleConfig();
  const [direct] = useState(() => directDeviceMode(storage) !== null);
  return direct ? <DirectPin {...props} /> : <FamilyPin {...props} />;
}

function FamilyPin(props: Props) {
  return <ProfilePinRedesign {...props} port={useFamilyOwnPin()} />;
}

function DirectPin(props: Props) {
  return <ProfilePinRedesign {...props} port={useDirectOwnPin()} />;
}
