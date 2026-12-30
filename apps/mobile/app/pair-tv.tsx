import { useLocalSearchParams } from "expo-router";
import { pairTvCodeOf } from "@tentacle-tv/shared";
import { PairTVScreen } from "@/screens/PairTVScreen";

/** « Jumeler votre TV ». Le QR code de la TV l'ouvre avec son code (`tentacle://pair-tv?code=…`, `tvLinks.ts`). */
export default function PairTVRoute() {
  const { code } = useLocalSearchParams<{ code?: string | string[] }>();
  return <PairTVScreen scanned={pairTvCodeOf(Array.isArray(code) ? code[0] : code)} />;
}
