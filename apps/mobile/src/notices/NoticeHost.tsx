import { memo, useCallback, useEffect, useState, useSyncExternalStore, type ReactElement } from "react";
import { AccessibilityInfo, Linking, StyleSheet, View } from "react-native";
import Animated, { FadeInUp, FadeOutUp } from "react-native-reanimated";
import { usePathname } from "expo-router";
import { useTranslation } from "react-i18next";
import {
  closeNoticeForSession, noticeContent, useClientNotice, useSetHintDismissed, type ClientNotice,
} from "@tentacle-tv/api-client";
import { noticeAutoHideMs, NOTICE_AUTO_HIDE_MS, type DismissibleHint, type NoticeId } from "@tentacle-tv/shared";
import { useIsAdmin } from "@/hooks/useIsAdmin";
import { useScreenReaderEnabled } from "@/hooks/useScreenReaderEnabled";
import { MIN_SERVER_VERSION, useServerCompat } from "@/hooks/useServerCompat";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { useMessageCountdown } from "@/session/useMessageCountdown";
import { useToastTop } from "@/kit/shell/ToastLane";
import { SHEET_MAX_WIDTH, spacing } from "@/theme";
import { haptic } from "@/utils/haptics";
import { NoticeCard, type NoticeCardAction, type NoticeCardSeverity, type NoticeIcon } from "./NoticeCard";
import { dismissToast, toastAppearance, useToasts } from "./toastStore";
import { useSwipeDismiss } from "./useSwipeDismiss";
import { useNoticesSettled } from "./useNoticesSettled";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";
import { readWhoGate, subscribeWhoGate } from "@/family/who/whoGate";
import { useTentacleHeld } from "@/octave/launch/tentacleHold";
import { startupOverlayAllowed } from "@/octave/launch/tentacleOverlays";

/**
 * Jamais sur un téléphone ni une tablette : « Nouveautés disponibles » invite à mettre à jour le SERVEUR, ce qui ne se fait pas d'ici.
 * Le tableau de bord, le web et le bureau le disent. (Damien, 28/12.)
 */
const NOT_HERE: ReadonlySet<NoticeId> = new Set(["serverNews"]);

/** Une fois masqué pour de bon : la phrase qui le dit, et « Annuler ». */
interface Confirmation {
  id: NoticeId;
  hint: DismissibleHint;
  text: string;
}

/**
 * Les avertissements surgissants du mobile et de l'iPad — la politique
 * partagée rendue : un seul à la fois, en haut, sous l'en-tête, largeur
 * bornée sur iPad ; jamais sur le lecteur (il attend la sortie) ni sur la
 * barre d'onglets. Une recommandation s'efface seule (6 s, suspendues tant
 * que le doigt la tient, que l'app est en arrière-plan ou qu'un lecteur
 * d'écran est actif) ; « Ne plus afficher » est une préférence du COMPTE.
 * Monté une fois, à la racine.
 */
export function NoticeHost() {
  const { t } = useTranslation(["notices", "errors"]);
  // Sous l'en-tête, comme tout avis : jamais sur le commutateur, la cloche ou un bouton de retour.
  const top = useToastTop();
  const isAdmin = useIsAdmin();
  const { serverVersion } = useServerCompat();
  const { serverUrl } = useServerUrl();
  const pending = useClientNotice({ isAdmin, serverVersion, minServer: MIN_SERVER_VERSION, suppressed: NOT_HERE });
  // En mode Octave, les avertissements de Tentacle attendent le retour aux films ; les messages brefs restent.
  const notice = startupOverlayAllowed("notices", useTentacleHeld()) ? pending : null;
  // « Qui regarde ? » d'abord : l'avertissement attend, son temps d'affichage compris, qu'on ait choisi.
  const choosing = useSyncExternalStore(subscribeWhoGate, readWhoGate, readWhoGate).phase !== "closed";
  const pathname = usePathname();
  const screenReader = useScreenReaderEnabled();
  const { mutate } = useSetHintDismissed();
  const [confirmation, setConfirmation] = useState<Confirmation | null>(null);
  const toasts = useToasts();
  // Ce qui vient après le démarrage (l'invitation aux avatars) attend que
  // l'avertissement ait tranché et se soit tu.
  const settled = useNoticesSettled(isAdmin);
  const showing = confirmation !== null || notice !== null || toasts.length > 0;
  useReportStartupOverlay("notices", showing ? "active" : settled ? "quiet" : "pending");

  const open = useCallback((path: string) => {
    if (serverUrl) void Linking.openURL(`${serverUrl}${path}`).catch(() => undefined);
  }, [serverUrl]);

  const dismissForGood = useCallback((current: ClientNotice, text: string) => {
    const hint = current.rule.hint;
    if (!hint) return;
    haptic("commit");
    setConfirmation({ id: current.id, hint, text });
    mutate({ hint, dismissed: true, mark: current.mark }, {
      onError: () => setConfirmation({ id: current.id, hint, text: t("errors:titleAction") }),
    });
  }, [mutate, t]);

  const undo = useCallback((current: Confirmation) => {
    haptic("tap");
    setConfirmation(null);
    mutate({ hint: current.hint, dismissed: false });
  }, [mutate]);

  // Le lecteur : rien par-dessus, l'avertissement attend la sortie.
  if (pathname.startsWith("/watch")) return null;

  let banner: ReactElement | null = null;
  if (confirmation) {
    banner = (
      <Banner
        key={`confirm-${confirmation.id}`}
        severity="info"
        icon="check"
        lines={[confirmation.text]}
        primary={{ label: t("notices:undo"), onPress: () => undo(confirmation) }}
        durationMs={screenReader ? null : NOTICE_AUTO_HIDE_MS}
        onDone={() => {
          setConfirmation(null);
          closeNoticeForSession(confirmation.id);
        }}
      />
    );
  } else if (notice && !choosing) {
    const content = noticeContent(notice);
    const lines = content.textKeys.map((key) => t(key, notice.values));
    const dismiss: NoticeCardAction | undefined = notice.canDismiss && content.dismissKey
      ? { label: t(content.dismissKey), onPress: () => dismissForGood(notice, t(content.dismissedKey ?? "")) }
      : undefined;
    banner = (
      <Banner
        key={notice.id}
        severity={notice.rule.severity}
        icon={content.icon}
        title={t(content.titleKey)}
        lines={lines}
        primary={{
          label: t(content.actionKey),
          onPress: () => {
            haptic("tap");
            open(content.actionPath);
            closeNoticeForSession(notice.id);
          },
        }}
        secondary={dismiss}
        durationMs={screenReader ? null : noticeAutoHideMs(notice.rule.severity)}
        onDone={() => closeNoticeForSession(notice.id)}
      />
    );
  }
  if (!banner && toasts.length === 0) return null;
  return (
    <View pointerEvents="box-none" style={[st.layer, { top }]}>
      {/* Les messages brefs d'abord (ce qui vient d'arriver), puis l'avertissement. */}
      {toasts.map((toast) => (
        <Banner
          key={`toast-${toast.id}`}
          {...(toast.appearance ?? toastAppearance(toast.tone))}
          title={toast.title}
          lines={toast.text ? [toast.text] : []}
          primary={toast.primary && { label: toast.primary.label, onPress: () => { dismissToast(toast.id); toast.primary?.onPress(); } }}
          secondary={toast.secondary && { label: toast.secondary.label, onPress: () => { dismissToast(toast.id); toast.secondary?.onPress(); } }}
          durationMs={NOTICE_AUTO_HIDE_MS}
          onDone={() => dismissToast(toast.id)}
        />
      ))}
      {banner}
    </View>
  );
}

interface BannerProps {
  severity: NoticeCardSeverity;
  icon: NoticeIcon;
  title?: string;
  lines: string[];
  primary?: NoticeCardAction;
  secondary?: NoticeCardAction;
  durationMs: number | null;
  onDone: () => void;
  /** `player` : posée sur la vidéo (cf. `NoticeCard`). */
  surface?: "app" | "player";
}

/** Une carte et son temps : le compte à rebours, la main qui le suspend, le geste qui la chasse. */
export const Banner = memo(function Banner({ severity, icon, title, lines, primary, secondary, durationMs, onDone, surface }: BannerProps) {
  const [held, setHeld] = useState(false);
  const countdown = useMessageCountdown(durationMs, held, onDone);
  const swipe = useSwipeDismiss(onDone);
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
        severity={severity}
        icon={icon}
        title={title}
        lines={lines}
        primary={primary}
        secondary={secondary}
        countdown={countdown}
        durationMs={durationMs}
        surface={surface}
        onClose={() => {
          haptic("tap");
          onDone();
        }}
      />
    </Animated.View>
  );
});

const st = StyleSheet.create({
  layer: { position: "absolute", left: spacing.md, right: spacing.md, alignItems: "center", gap: spacing.sm, zIndex: 900, elevation: 20 },
  item: { width: "100%", maxWidth: SHEET_MAX_WIDTH },
});
