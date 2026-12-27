import { memo, useEffect, useState } from "react";
import { AccessibilityInfo, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Spinner, Txt } from "@/kit";
import { GRAPHITE_FILL, type PlayerLayout } from "./screenTokens";

/** En deçà, un à-coup ne se montre pas : la roue clignoterait à chaque saut. */
const SHOW_AFTER_MS = 350;

/** Vrai quand l'attente dure assez pour être vue. */
export function useLasting(waiting: boolean): boolean {
  const [lasting, setLasting] = useState(false);
  useEffect(() => {
    if (!waiting) return setLasting(false);
    const timer = setTimeout(() => setLasting(true), SHOW_AFTER_MS);
    return () => clearTimeout(timer);
  }, [waiting]);
  return waiting && lasting;
}

/** Le film se fait attendre, commandes retirées : la roue seule. Un saut que le serveur prépare finit par se dire, sous elles. */
export const WaitingMark = memo(function WaitingMark({ layout, turning, slow }: { layout: PlayerLayout; turning: boolean; slow: boolean }) {
  const { t } = useTranslation("player");
  useEffect(() => { if (slow) AccessibilityInfo.announceForAccessibility(t("seekPreparing")); }, [slow, t]);
  return (
    <View pointerEvents="none" style={[StyleSheet.absoluteFill, st.middle]}>
      {turning ? <Spinner size={44} color="#ffffff" /> : null}
      {slow ? (
        <View style={[st.said, { top: layout.height / 2 + layout.play / 2 + 14 }]}>
          <Txt kind="note" color="#ffffff" center>{t("seekPreparing")}</Txt>
        </View>
      ) : null}
    </View>
  );
});

const st = StyleSheet.create({
  middle: { alignItems: "center", justifyContent: "center" },
  said: { position: "absolute", maxWidth: 380, paddingHorizontal: 16, paddingVertical: 8, borderRadius: 18, backgroundColor: GRAPHITE_FILL },
});
