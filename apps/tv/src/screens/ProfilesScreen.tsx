import { useState } from "react";
import type { NativeStackScreenProps } from "@react-navigation/native-stack";
import { useTentacleConfig } from "@tentacle-tv/api-client";
import { directDeviceMode } from "@tentacle-tv/tv-core";
import type { RootStackParamList } from "../navigation/types";
import { DirectProfilesRedesign } from "../redesignWiring/profiles/DirectProfilesRedesign";
import { ProfilesRedesign } from "../redesignWiring/profiles/ProfilesRedesign";

type Props = NativeStackScreenProps<RootStackParamList, "Profiles">;

/**
 * « Qui regarde ? » — les profils de la Famille d'une TV jumelée
 * (`auth/profileEnrollment.ts`), ou les comptes Jellyfin d'une TV sans serveur
 * Tentacle. Décidé à l'arrivée : un choix qui ouvre un compte ne change pas
 * d'écran sous lui.
 */
export function ProfilesScreen(props: Props) {
  const { storage } = useTentacleConfig();
  const [direct] = useState(() => directDeviceMode(storage) !== null);
  return direct ? <DirectProfilesRedesign {...props} /> : <ProfilesRedesign {...props} />;
}
