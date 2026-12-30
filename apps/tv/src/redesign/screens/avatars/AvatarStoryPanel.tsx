import { memo, useState } from "react";
import { ActivityIndicator, Image, StyleSheet, Text, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { AVATAR_GALLERY_ACTIONS_GROUP, AVATAR_GALLERY_LATER_KEY, type AvatarGalleryPhase } from "@tentacle-tv/tv-core";
import type { AvatarCollection } from "@tentacle-tv/shared";
import { SoftGradient, STAGE_SIZE } from "../../background/SoftGradient";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { Icon } from "../../icons/Icon";
import { useRemoteHints } from "../../remote/remoteHints";
import { DisplayTitle } from "../../text/DisplayTitle";
import { colors, fonts, text } from "../../theme/tokens";
import { PORTRAIT_WIDTH, PortraitFrame } from "../profiles/DuoStage";
import type { AvatarGalleryCharacter } from "./avatarGalleryTypes";
import { useTemperamentMotion } from "./temperamentMotion";

/**
 * Le personnage que le focus désigne, PLEIN CADRE à droite : il fait son geste
 * en arrivant ; sur lui, sa collection, son nom, son histoire, ce que devient
 * le choix, et « Plus tard ». Le groupe couvre toute la colonne : DROITE depuis
 * n'importe quelle ligne de la grille y entre.
 */
export const AvatarStoryPanel = memo(function AvatarStoryPanel({ character, collection, guestName, phase, onLater }: {
  /** Le personnage désigné (ou en cours d'envoi) ; null : la grille est vide. */
  character: AvatarGalleryCharacter | null;
  collection: AvatarCollection | null;
  guestName: string | null;
  phase: AvatarGalleryPhase;
  onLater?: () => void;
}) {
  const { t } = useTranslation("avatars");
  // « Plus tard » focalisé : OK ne prendrait personne, l'indication se tait.
  const [laterFocused, setLaterFocused] = useState(false);
  return (
    <FocusGroup focusKey={AVATAR_GALLERY_ACTIONS_GROUP} style={styles.panel}>
      <PortraitFrame layerKey={character?.id ?? ""} item={character} render={paint} />
      <View style={styles.caption} pointerEvents="box-none">
        {character ? (
          <>
            <Text style={styles.collection}>{collection ? t(`collections.${collection}`) : " "}</Text>
            <DisplayTitle max={116} width={CAPTION} lines={1} color="#fff">{t(`characters.${character.id}.name`)}</DisplayTitle>
            <Text style={styles.story} numberOfLines={3}>{t(`characters.${character.id}.story`)}</Text>
          </>
        ) : null}
        <Status character={character} guestName={guestName} phase={phase} hint={!laterFocused} />
        <View style={styles.actions}>
          <PillButton label={t("tv.later")} size="md" focusKey={AVATAR_GALLERY_LATER_KEY} onPress={onLater} onFocusChange={setLaterFocused} />
        </View>
      </View>
    </FocusGroup>
  );
});

const paint = (character: AvatarGalleryCharacter | null) => (character ? <Portrait character={character} /> : null);

/** Son grand portrait : la vignette d'abord (déjà là), l'image entière par-dessus dès qu'elle arrive. */
function Portrait({ character }: { character: AvatarGalleryCharacter }) {
  const motion = useTemperamentMotion(character.temperament, character.id, 0.4);
  return (
    <View style={[styles.portrait, { backgroundColor: character.tone }]}>
      <Animated.View style={[StyleSheet.absoluteFill, motion]}>
        <Image source={character.thumb} style={styles.image} resizeMode="cover" fadeDuration={0} />
        <Image source={character.portrait} style={styles.image} resizeMode="cover" fadeDuration={0} />
      </Animated.View>
      {/* Le pied du portrait s'assombrit sous son histoire ; il se fond à gauche dans la page, avec lui. */}
      <SoftGradient width={PORTRAIT_WIDTH} height={SHADE} colors={["rgba(12, 6, 22, 0)", "rgba(12, 6, 22, 0.86)", "rgba(12, 6, 22, 0.94)"]} locations={[0, 0.5, 1]} style={styles.shade} />
    </View>
  );
}

/** Ce que devient le choix : l'indication de la touche, l'attente, la réussite ou l'échec. */
function Status({ character, guestName, phase, hint }: {
  character: AvatarGalleryCharacter | null;
  guestName: string | null;
  phase: AvatarGalleryPhase;
  /** L'indication « OK : prendre … » : seulement quand un personnage a le focus. */
  hint: boolean;
}) {
  const { t } = useTranslation("avatars");
  const hints = useRemoteHints();
  const name = character ? t(`characters.${character.id}.name`) : "";
  if (phase.kind === "sending") {
    return (
      <View style={styles.status}>
        <ActivityIndicator size="small" color={colors.textSecondary} />
        <Text style={styles.statusText}>{t("applying")}</Text>
      </View>
    );
  }
  if (phase.kind === "done") {
    return (
      <View style={styles.status}>
        <Icon name="check" size={28} color={colors.accent} />
        <Text style={[styles.statusText, styles.done]} numberOfLines={2}>
          {guestName ? t("tv.doneGuest", { name, guest: guestName }) : t("tv.done", { name })}
        </Text>
      </View>
    );
  }
  if (phase.failedId !== null) {
    return (
      <View style={styles.status}>
        <Icon name="alert" size={28} color={colors.warningFg} />
        <Text style={[styles.statusText, styles.failed]} numberOfLines={2}>{t("tv.failed")}</Text>
      </View>
    );
  }
  return (
    <View style={styles.status}>
      <Text style={styles.statusText} numberOfLines={1}>{character && hint ? t(hints.avatarChoose, { name }) : " "}</Text>
    </View>
  );
}

/** Le groupe s'arrête avant la grille : sous une tuile, HAUT et BAS n'y tomberaient pas. */
const GROUP_WIDTH = PORTRAIT_WIDTH - 44;
const CAPTION = 660;
const SHADE = 760;

const styles = StyleSheet.create({
  panel: { position: "absolute", right: 0, top: 0, bottom: 0, width: GROUP_WIDTH },
  portrait: { flex: 1, overflow: "hidden" },
  // À peine plus grand que son cadre : son geste ne découvre aucun bord.
  image: { ...StyleSheet.absoluteFillObject, width: "100%", height: "100%", transform: [{ scale: 1.08 }] },
  shade: { top: STAGE_SIZE.height - SHADE },
  caption: { position: "absolute", right: 80, bottom: 54, width: CAPTION },
  collection: { ...fonts.bold, fontSize: 25, lineHeight: 34, color: colors.accent, marginBottom: 10 },
  story: { ...text.body, color: "rgba(255, 255, 255, 0.88)", marginTop: 14 },
  status: { flexDirection: "row", alignItems: "center", gap: 14, minHeight: 40, marginTop: 22, marginBottom: 20 },
  statusText: { ...text.small, color: "rgba(255, 255, 255, 0.72)", flexShrink: 1 },
  done: { color: "#fff" },
  failed: { color: colors.warningFg },
  actions: { flexDirection: "row", alignItems: "center" },
});
