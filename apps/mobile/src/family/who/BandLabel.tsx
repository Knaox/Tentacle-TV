import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { LinearGradient } from "expo-linear-gradient";
import type { WhoTile } from "@tentacle-tv/core/generated/WhoTile";
import { GiantTitle, Icon, Spinner, Txt, useKitSize } from "@/kit";
import { useWhoWords } from "./whoWords";

interface BandLabelProps {
  tile: WhoTile;
  pad: boolean;
  /** La largeur de sa bande : un nom long s'y réduit, il ne se coupe pas. */
  width: number;
  /** Ce que le bord de l'écran prend sous le nom. */
  bottom: number;
  /** Son profil tarde à s'ouvrir. */
  busy?: boolean;
}

/** Le voile sous un nom : la couleur du bas d'une scène, jamais un noir plat. */
const VEIL = ["rgba(20, 13, 26, 0)", "rgba(20, 13, 26, 0.34)", "rgba(20, 13, 26, 0.84)"] as const;

/** Le nom d'un profil au bas de sa bande, et ce qui le précise : son code, sa place, un blocage. */
export const BandLabel = memo(function BandLabel({ tile, pad, width, bottom, busy = false }: BandLabelProps) {
  const { t, caption } = useWhoWords();
  const { wide } = useKitSize();
  const said = busy
    ? t("familyMobile:launch.opening")
    : tile.caption ? caption(tile.caption) : tile.needsPin ? t("familyWeb:owned.pinOn") : null;
  return (
    <LinearGradient pointerEvents="none" colors={[...VEIL]} locations={[0, 0.42, 1]} style={[st.veil, pad ? st.pad : st.phone, { paddingBottom: (pad ? 26 : 12) + bottom }]}>
      <GiantTitle size="page" max={pad ? (wide ? 45 : 35) : 52} lines={1} width={width - 2 * (pad ? st.pad : st.phone).paddingHorizontal} center={pad}>{tile.name}</GiantTitle>
      {said ? (
        <View style={[st.line, pad && st.center]}>
          {busy ? <Spinner size={14} tone="ink" /> : tile.needsPin || tile.locked ? <Icon name="lock-fill" size={14} tone={tile.locked ? "bad" : "ink"} /> : null}
          <Txt kind="metaStrong" tone={tile.locked && !busy ? "bad" : "ink"} lines={1}>{said}</Txt>
        </View>
      ) : null}
    </LinearGradient>
  );
});

const st = StyleSheet.create({
  veil: { position: "absolute", left: 0, right: 0, bottom: 0 },
  phone: { paddingTop: 44, paddingHorizontal: 22 },
  pad: { paddingTop: 90, paddingHorizontal: 14 },
  line: { flexDirection: "row", alignItems: "center", gap: 7, marginTop: 4 },
  center: { justifyContent: "center" },
});
