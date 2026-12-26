import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Animated, Easing, View, Text, StyleSheet } from "react-native";
import { Image } from "expo-image";
import { useTranslation } from "react-i18next";
import {
  RECO_LEAVE_MS, recoPosterUrl, useIsFavoritePending, useIsRecoLeaving, useIsWatchlistPending, useJellyfinClient,
  useRecoMarkerItem,
} from "@tentacle-tv/api-client";
import { titleKey, topLabelInsetRight } from "@tentacle-tv/shared";
import type { RecoRowItem } from "@tentacle-tv/api-client";
import { Badge, PressableCard } from "@/components/ui";
import { Origin } from "@/kit/navigation/Origin";
import { typography, RADIUS, SHADOW_RN, FONT_FAMILY, motion, useThemedStyles, type AppTheme } from "@/theme";
import { useCardWidth } from "@/contexts/CardDensityContext";
import { CardMarkerLayer } from "@/components/cards/CardMarkerLayer";
import { useCardSheetOpener } from "@/components/cards/sheet/cardSheetContext";
import { recoSheetTarget } from "@/components/cards/sheet/cardSheetTarget";
import { useExternalTitleState } from "@/components/external/useExternalTitle";

interface Props {
  item: RecoRowItem;
  /** Faux : nulle part où aller (hors bibliothèque, sans catalogue Vigie) —
   *  la carte le dit, l'appui ne fait rien. */
  canOpen: boolean;
  /** L'appui rend SON titre : l'appelant passe une fonction stable (le `memo` tient). */
  onPress: (item: RecoRowItem) => void;
  /** L'appui long ; absent, la feuille des cartes de la portée (variante `reco`). */
  onLongPress?: () => void;
  /** La raison verbalisée (« Parce que vous avez aimé… »), sous le titre — la page Pour vous. */
  reason?: string;
}

/**
 * Une carte de recommandation (2:3) : l'affiche Jellyfin d'un titre en
 * bibliothèque, TMDB sinon. Même gabarit et mêmes MARQUEURS que
 * MobileMediaCard (`CardMarkerLayer` sur le visage `useRecoMarkerItem` — les
 * items ne sont pas des MediaItem) : la note globale et la vôtre en bas à gauche, la pastille Ma
 * liste / favori / vu en haut à droite. En haut à gauche, empilés : « À la
 * demande » hors bibliothèque (ou l'état que l'extension en donne : « Demandé »),
 * « Découverte » pour une exploration. L'appui long ouvre, par la portée
 * (`CardSheetScope`), la feuille qui revient au titre — au doigt, pas de
 * survol : en bibliothèque, la feuille des cartes, variante `reco` (lecture,
 * Ma liste, favori, vu, la note, le refus) ; hors bibliothèque, celle des
 * cartes Vigie (« Demander », Ma liste à l'arrivée, la note, le refus).
 * Jugée depuis la feuille (Ma liste, cœur, vu, note), elle s'efface quand la
 * feuille se referme, avant de quitter la rangée.
 */

/** Sortie : accélération, comme la classe `.reco-card-leaving` du web. */
const LEAVE_EASING = Easing.bezier(0.4, 0, 1, 1);
export const RecoCard = memo(function RecoCard({ item, canOpen, onPress, onLongPress, reason }: Props) {
  const { t } = useTranslation("reco");
  const client = useJellyfinClient();
  const st = useThemedStyles(makeStyles);
  const width = useCardWidth();
  const [imgError, setImgError] = useState(false);
  const poster = recoPosterUrl(item, (id) => client.getImageUrl(id, "Primary", { width: 300, quality: 80 }));
  const showFallback = !poster || imgError;
  const onDemand = item.jellyfinItemId === null;
  const face = useRecoMarkerItem(item);
  // Hors bibliothèque : la pastille dit l'état que l'extension donne du titre
  // (« Demandé »…), et Ma liste est une mise de côté jusqu'à l'arrivée.
  const state = useExternalTitleState(onDemand ? { mediaType: item.mediaType, tmdbId: item.tmdbId } : null);
  const externalKey = onDemand ? titleKey(item.mediaType, item.tmdbId) : null;
  const pending = useIsWatchlistPending(externalKey);
  const liked = useIsFavoritePending(externalKey);
  // La pastille d'états (Ma liste, cœur) tient le coin opposé : l'étiquette
  // « À la demande » s'arrête avant elle, et passe sur deux lignes plutôt
  // que de se tronquer.
  const labelRight = topLabelInsetRight(onDemand ? Number(pending) + Number(liked) : 0, 7);
  const openSheet = useCardSheetOpener();
  const leaving = useIsRecoLeaving(item.key);
  // Un Animated.Value par carte, sans rien animer au repos : le pilote natif
  // ne prend la main que pendant le fondu (opacité + échelle).
  const [presence] = useState(() => new Animated.Value(1));
  const scale = useMemo(() => presence.interpolate({ inputRange: [0, 1], outputRange: [0.94, 1] }), [presence]);
  // Au montage, RIEN à poser : la valeur vaut déjà 1. La reposer passait par
  // `setNativeProps` (la valeur n'est pas encore native), une validation
  // synchrone par carte sous Fabric : ~37 ms chacune sur Android, 3,7 s de fil
  // JS pour la page « Pour vous ». Seule une sortie ANNULÉE (la carte reste)
  // rend la carte pleine.
  const wasLeaving = useRef(false);
  useEffect(() => {
    if (!leaving) {
      if (wasLeaving.current) presence.setValue(1);
      wasLeaving.current = false;
      return undefined;
    }
    wasLeaving.current = true;
    const fade = Animated.timing(presence, {
      toValue: 0,
      duration: motion.respectReducedMotion(RECO_LEAVE_MS),
      easing: LEAVE_EASING,
      useNativeDriver: true,
    });
    fade.start();
    return () => fade.stop();
  }, [leaving, presence]);
  const handlePress = useCallback(() => onPress(item), [onPress, item]);
  const handleLongPress = onLongPress ?? (openSheet ? () => openSheet(recoSheetTarget(item)) : undefined);
  const subtitle = onDemand && !canOpen
    ? [item.year, t("unavailableHint")].filter(Boolean).join(" — ")
    : item.year != null ? String(item.year) : null;

  return (
    <Animated.View style={{ opacity: presence, transform: [{ scale }] }} pointerEvents={leaving ? "none" : "auto"}>
      <PressableCard
        onPress={canOpen ? handlePress : undefined}
        onLongPress={handleLongPress}
        style={{ width, opacity: canOpen ? 1 : 0.7 }}
        accessibilityRole="button"
        accessibilityLabel={`${item.title}${item.year ? `, ${item.year}` : ""}`}
      >
        <Origin id={item.jellyfinItemId ? `media:${item.jellyfinItemId}` : null} image={showFallback ? null : poster} radius={RADIUS.lg} style={st.poster}>
          <View style={st.imageClip} pointerEvents="none">
            {showFallback ? (
              <View style={st.fallback}>
                <Text style={st.fallbackLetter}>{item.title.charAt(0).toUpperCase()}</Text>
              </View>
            ) : (
              <Image
                source={{ uri: poster }}
                style={StyleSheet.absoluteFill}
                contentFit="cover"
                onError={() => setImgError(true)}
                transition={250}
              />
            )}
          </View>
          {/* Posés sur l'affiche : blanc/noir constants (« À la demande »), dégradé
              de marque (« Découverte ») — les couleurs du web. */}
          {(onDemand || item.exploration) && (
            <View style={[st.badges, { right: labelRight }]} pointerEvents="none">
              {onDemand && <Badge label={state?.badge?.label ?? t("onDemandBadge")} variant="onMedia" lines={2} />}
              {item.exploration && <Badge label={t("explorationBadge")} variant="gradient" lines={2} />}
            </View>
          )}
          {/* Les marqueurs de toutes les cartes, à leurs places communes. */}
          <CardMarkerLayer
            item={face}
            communityRating={item.voteAverage}
            inWatchlist={onDemand ? pending : undefined}
            isFavorite={onDemand ? liked : undefined}
          />
        </Origin>
        <Text numberOfLines={1} style={st.title}>{item.title}</Text>
        {subtitle && <Text numberOfLines={1} style={st.year}>{subtitle}</Text>}
        {reason && <Text numberOfLines={2} style={st.reason}>{reason}</Text>}
      </PressableCard>
    </Animated.View>
  );
});

const makeStyles = (t: AppTheme) => StyleSheet.create({
  poster: { aspectRatio: 2 / 3, borderRadius: RADIUS.lg, backgroundColor: t.colors.surface.s2, ...SHADOW_RN.elev2 },
  imageClip: { ...StyleSheet.absoluteFillObject, borderRadius: RADIUS.lg, overflow: "hidden", backgroundColor: t.colors.surface.s2 },
  fallback: { ...StyleSheet.absoluteFillObject, alignItems: "center", justifyContent: "center", backgroundColor: t.colors.surface.s2 },
  fallbackLetter: { fontSize: 36, fontFamily: FONT_FAMILY.extrabold, color: t.colors.text.disabled, letterSpacing: -0.5 },
  badges: { position: "absolute", top: 7, left: 7, alignItems: "flex-start", gap: 4 },
  title: { ...typography.small, fontSize: 13, fontFamily: FONT_FAMILY.semibold, color: t.colors.text.primary, marginTop: 8, letterSpacing: -0.1 },
  year: { ...typography.badge, fontFamily: FONT_FAMILY.medium, color: t.colors.text.tertiary, marginTop: 2 },
  reason: { fontSize: 11.5, lineHeight: 15, fontFamily: FONT_FAMILY.medium, color: t.colors.text.tertiary, marginTop: 3 },
});
