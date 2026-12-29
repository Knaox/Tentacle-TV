import { memo, useCallback, useEffect, useState, useSyncExternalStore } from "react";
import { AccessibilityInfo, Linking, StyleSheet, View } from "react-native";
import Animated, { FadeInUp, FadeOutUp } from "react-native-reanimated";
import { usePathname } from "expo-router";
import type { AdminNotice } from "@tentacle-tv/core/generated/appUpdate/AdminNotice";
import type { AdminNoticeGesture } from "@tentacle-tv/core/generated/appUpdate/AdminNoticeGesture";
import { useScreenReaderEnabled } from "@/hooks/useScreenReaderEnabled";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { SkinProvider } from "@/kit";
import { useToastTop } from "@/kit/shell/ToastLane";
import { SHEET_MAX_WIDTH, spacing } from "@/theme";
import { haptic } from "@/utils/haptics";
import { useSay } from "@/utils/said";
import { NoticeCard } from "./NoticeCard";
import { useAdminNotices } from "./useAdminNotices";
import { useNoticeCountdown } from "./useNoticeCountdown";
import { useSwipeDismiss } from "./useSwipeDismiss";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";
import { readWhoGate, subscribeWhoGate } from "@/family/who/whoGate";
import { useTentacleHeld } from "@/octave/launch/tentacleHold";
import { startupOverlayAllowed } from "@/octave/launch/tentacleOverlays";

/**
 * Les avertissements de l'administrateur sur le mobile et l'iPad : un seul à
 * la fois, en haut, sous l'en-tête, largeur bornée sur iPad ; jamais sur le
 * lecteur (il attend la sortie) ni sur la barre d'onglets. Une recommandation
 * s'efface seule, son temps suspendu tant que le doigt la tient, que l'app est
 * en arrière-plan ou qu'un lecteur d'écran est actif. Le moteur choisit
 * lequel, écrit ses phrases et retient « Ne plus afficher ».
 * Monté une fois, à la racine.
 */
export function NoticeHost() {
  // Sous l'en-tête, comme tout avis : jamais sur le commutateur, la cloche ou un bouton de retour.
  const top = useToastTop();
  const { serverUrl } = useServerUrl();
  const { notice: pending, settled, act } = useAdminNotices();
  // En mode Octave, les avertissements de Tentacle attendent le retour aux films.
  const notice = startupOverlayAllowed("notices", useTentacleHeld()) || pending?.confirms ? pending : null;
  // « Qui regarde ? » d'abord : l'avertissement attend, son temps d'affichage compris, qu'on ait choisi.
  const choosing = useSyncExternalStore(subscribeWhoGate, readWhoGate, readWhoGate).phase !== "closed";
  const pathname = usePathname();
  // Ce qui vient après le démarrage (l'invitation aux avatars) attend que
  // l'avertissement ait tranché et se soit tu.
  useReportStartupOverlay("notices", notice !== null ? "active" : settled ? "quiet" : "pending");

  const press = useCallback(({ confirms, path }: AdminNotice) => {
    haptic("tap");
    if (confirms) return act("undo");
    if (serverUrl && path) void Linking.openURL(`${serverUrl}${path}`).catch(() => undefined);
    act("close");
  }, [act, serverUrl]);

  // Le lecteur : rien par-dessus, l'avertissement attend la sortie.
  if (pathname.startsWith("/watch") || !notice || (choosing && !notice.confirms)) return null;
  return (
    <SkinProvider>
      <View pointerEvents="box-none" style={[st.layer, { top }]}>
        <Banner key={`${notice.id}-${notice.confirms}`} notice={notice} onPress={press} act={act} />
      </View>
    </SkinProvider>
  );
}

interface BannerProps {
  notice: AdminNotice;
  onPress: (notice: AdminNotice) => void;
  act: (gesture: AdminNoticeGesture) => void;
}

/** Une carte et son temps : le compte à rebours, la main qui le suspend, le geste qui la chasse. */
const Banner = memo(function Banner({ notice, onPress, act }: BannerProps) {
  const { say } = useSay();
  const reader = useScreenReaderEnabled();
  const [held, setHeld] = useState(false);
  const close = useCallback(() => act("close"), [act]);
  useNoticeCountdown(reader ? null : notice.staysMs, held, close);
  const swipe = useSwipeDismiss(close);
  const title = notice.title ? say(notice.title) : undefined;
  const lines = notice.lines.map(say);
  const announcement = [title, ...lines].filter(Boolean).join(". ");
  useEffect(() => {
    AccessibilityInfo.announceForAccessibility(announcement);
  }, [announcement]);
  return (
    <Animated.View
      entering={FadeInUp.duration(240)}
      exiting={FadeOutUp.duration(160)}
      style={[st.item, swipe.style]}
      {...swipe.panHandlers}
      onTouchStart={() => setHeld(true)}
      onTouchEnd={() => setHeld(false)}
      onTouchCancel={() => setHeld(false)}
    >
      <NoticeCard
        blocking={notice.blocking}
        icon={notice.icon}
        title={title}
        lines={lines}
        primary={{ label: say(notice.label), onPress: () => onPress(notice) }}
        secondary={notice.dismiss ? { label: say(notice.dismiss), onPress: () => { haptic("commit"); act("dismiss"); } } : undefined}
        onClose={() => { haptic("tap"); close(); }}
      />
    </Animated.View>
  );
});

const st = StyleSheet.create({
  layer: { position: "absolute", left: spacing.md, right: spacing.md, alignItems: "center", gap: spacing.sm, zIndex: 900, elevation: 20 },
  item: { width: "100%", maxWidth: SHEET_MAX_WIDTH },
});
