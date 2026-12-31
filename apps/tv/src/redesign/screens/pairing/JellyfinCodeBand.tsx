import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import type { JellyfinCode } from "./pairingTypes";
import { codeGroups } from "./readable";

/**
 * Quick Connect, au-dessus des identifiants d'un Jellyfin en direct : le code à approuver depuis une app Jellyfin déjà
 * connectée. La bande garde sa hauteur dans tous ses états — demandé, renouvelé, coupé sur ce serveur — : rien ne se
 * déplace sous le focus. Elle ne se focalise pas : il n'y a rien à y faire avec la télécommande.
 */
const HINTS: Record<JellyfinCode["status"], string> = {
  loading: "tvJellyfinCodeComing",
  active: "tvJellyfinQuickHint",
  disabled: "tvJellyfinCodeOff",
  unavailable: "tvJellyfinCodeUnavailable",
};

export const JellyfinCodeBand = memo(function JellyfinCodeBand({ code }: { code: JellyfinCode }) {
  const { t } = useTranslation("pairing");
  const skin = useSkin();
  const active = code.status === "active";
  return (
    <View style={[styles.band, { backgroundColor: skin.fill }]}>
      <View style={styles.texts}>
        <Text style={[styles.title, { color: skin.ink }]} numberOfLines={1}>{t("quick.nameJellyfin")}</Text>
        <Text style={[styles.hint, { color: skin.ink3 }]} numberOfLines={2}>{t(active && code.renewed ? "tvJellyfinCodeRenewed" : HINTS[code.status])}</Text>
      </View>
      {active ? <Text style={[styles.code, { color: skin.ink }]}>{codeGroups(code.code).join(" ")}</Text> : null}
      {code.status === "loading" ? <ActivitySpinner size="large" color={skin.ink} /> : null}
    </View>
  );
});

const styles = StyleSheet.create({
  band: { flexDirection: "row", alignItems: "center", gap: 24, height: 144, borderRadius: 28, borderCurve: "circular", paddingHorizontal: 30, marginBottom: 18 },
  texts: { flex: 1 },
  title: { ...fonts.bold, fontSize: 28, lineHeight: 38 },
  hint: { ...fonts.medium, fontSize: 23, lineHeight: 31 },
  code: { ...fonts.displayMid, fontSize: 60, lineHeight: 70, letterSpacing: 3 },
});
