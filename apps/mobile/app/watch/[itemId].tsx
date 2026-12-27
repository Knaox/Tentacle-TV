import { StyleSheet } from "react-native";
import { useLocalSearchParams } from "expo-router";
import { SafeAreaProvider } from "react-native-safe-area-context";
import { readWatchAddress } from "@/player/session/playerAddress";
import { PlayerScreen } from "@/player/screen/PlayerScreen";

/**
 * Le lecteur (`/watch/<titre>`). Tout vient de la séance du moteur : le fichier gardé sur l'appareil ou le flux du serveur, où il
 * commence, ce qui ne va pas et pourquoi.
 */
export default function WatchRoute() {
  const address = readWatchAddress(useLocalSearchParams());
  // Les marges se mesurent ICI, à la rotation : celles de la racine restent un instant celles du portrait.
  return (
    <SafeAreaProvider style={st.black}>
      <PlayerScreen {...address} />
    </SafeAreaProvider>
  );
}

const st = StyleSheet.create({ black: { flex: 1, backgroundColor: "#000" } });
