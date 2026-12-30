import { memo, useCallback, useMemo, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { AvatarCollection } from "@tentacle-tv/shared";
import { DisplayTitle } from "../../text/DisplayTitle";
import { colors, text } from "../../theme/tokens";
import { DUO_LEFT } from "../profiles/DuoStage";
import { AVATAR_GRID_OUTER_WIDTH, AVATAR_GRID_ROOM, AVATAR_GRID_WIDTH, AvatarGrid } from "./AvatarGrid";
import { AvatarStoryPanel } from "./AvatarStoryPanel";
import type { AvatarGalleryCharacter, AvatarGalleryViewProps } from "./avatarGalleryTypes";

export type {
  AvatarGalleryCharacter,
  AvatarGalleryModel,
  AvatarGallerySectionModel,
  AvatarGalleryViewProps,
} from "./avatarGalleryTypes";

/**
 * La GALERIE DES AVATARS (Apple TV, Android TV) — « Votre photo » : la troupe
 * en grille à gauche, collection par collection ; à droite, plein cadre, le
 * personnage que le focus désigne, son nom et son histoire. OK le prend comme
 * photo ; « Plus tard » (et Retour, décidé par l'intégration) sort sans rien
 * changer. Aucune croix.
 *
 * Pas de barre de navigation : la page est une étape (première entrée dans un
 * profil) ou un détour des réglages.
 *
 * Clés : `avatarGallery:tile:<id>`, `avatarGallery:later` ; groupes
 * `avatarGallery:grid`, `avatarGallery:actions` (tv-core `avatars/avatarGallery`).
 */
export const AvatarGalleryView = memo(function AvatarGalleryView({ model, onPick, onLater }: AvatarGalleryViewProps) {
  const { sections, phase, guestName } = model;
  const { t } = useTranslation("avatars");
  const [focusedId, setFocusedId] = useState<string | null>(null);
  const onTileFocus = useCallback((id: string, focused: boolean) => {
    if (focused) setFocusedId(id);
  }, []);

  const index = useMemo(() => {
    const byId = new Map<string, { character: AvatarGalleryCharacter; collection: AvatarCollection }>();
    for (const section of sections) for (const character of section.characters) byId.set(character.id, { character, collection: section.collection });
    return byId;
  }, [sections]);

  // Pendant l'envoi et sa confirmation, le panneau garde le personnage choisi ;
  // sinon, le dernier désigné — par défaut le premier, celui de l'entrée.
  const shownId = phase.kind === "browsing" ? focusedId : phase.id;
  const first = sections[0]?.characters[0];
  const shown = (shownId ? index.get(shownId) : undefined) ?? (first ? index.get(first.id) : undefined) ?? null;

  return (
    <View style={styles.root}>
      <AvatarStoryPanel
        character={shown?.character ?? null}
        collection={shown?.collection ?? null}
        guestName={guestName}
        phase={phase}
        onLater={onLater}
      />
      <View style={styles.head} pointerEvents="none">
        <DisplayTitle max={116} width={AVATAR_GRID_WIDTH} lines={1}>{guestName ? t("guest.title", { name: guestName }) : t("yourPhoto")}</DisplayTitle>
        <Text style={styles.subtitle} numberOfLines={1}>{guestName ? t("tv.subtitleGuest") : t("tv.subtitle")}</Text>
      </View>
      <View style={styles.grid}>
        <AvatarGrid sections={sections} phase={phase} onPick={onPick} onFocusChange={onTileFocus} />
      </View>
    </View>
  );
});

const HEAD_TOP = 72;
const GRID_TOP = 236;

const styles = StyleSheet.create({
  root: { flex: 1, backgroundColor: colors.bgTop },
  head: { position: "absolute", left: DUO_LEFT, top: HEAD_TOP, width: AVATAR_GRID_WIDTH },
  subtitle: { ...text.body, marginTop: 12 },
  // Jusqu'au pied de l'écran : la troupe continue dessous, et cela se voit.
  grid: { position: "absolute", left: DUO_LEFT - AVATAR_GRID_ROOM, top: GRID_TOP, bottom: 0, width: AVATAR_GRID_OUTER_WIDTH },
});
