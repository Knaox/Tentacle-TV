import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { BACK_TOP, BackButton } from "../../controls/BackButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { useSkin } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";
import { GiantTitle } from "../detail/GiantTitle";

/**
 * L'en-tête de Parcourir : la croix Retour en haut à gauche (la sortie se
 * VOIT, parité LG — `BackButton`, la même partout), puis le NOM en géant — un
 * genre, un studio —, et dessous, en une phrase, ce que c'est et combien de
 * titres. Une personne a sa page à elle (`PersonView`).
 *
 * Clé de focus : `browse:back`. Clé de groupe : `browse:header` — l'en-tête
 * entier, sur toute la largeur : « haut » depuis n'importe quelle affiche de la
 * première rangée y trouve la croix, même loin d'elle.
 */

export type BrowseKind = "genre" | "studio";

export interface BrowseHeaderProps {
  kind: BrowseKind;
  /** Genre, Studio. */
  kicker: string;
  name: string;
  meta?: string;
  /** La colonne s'arrête à la mascotte d'une page vide. */
  narrow?: boolean;
  onBack?: () => void;
}

const NAME_MAX = 200;
const WIDTH = 1920 - TV_STAGE.contentLeft - TV_STAGE.safe.x;
/** Ce que la mascotte d'une page vide laisse au texte. */
const NARROW_WIDTH = 900;

export const BrowseHeader = memo(function BrowseHeader({ kicker, name, meta, narrow = false, onBack }: BrowseHeaderProps) {
  const { ink2 } = useSkin();
  const column = narrow ? NARROW_WIDTH : WIDTH;
  return (
    <FocusGroup focusKey="browse:header" style={styles.header}>
      <View style={styles.back}>
        <BackButton focusKey="browse:back" onPress={onBack} />
      </View>
      <View style={styles.texts}>
        <GiantTitle title={name} max={NAME_MAX} width={column} />
        <Text style={[styles.meta, { color: ink2 }]} numberOfLines={narrow ? 2 : 1}>{meta ? `${kicker} · ${meta}` : kicker}</Text>
      </View>
    </FocusGroup>
  );
});

const styles = StyleSheet.create({
  header: { marginBottom: 48 },
  // La grille commence à la marge du haut : la croix descend à sa place commune.
  back: { alignSelf: "flex-start", marginTop: BACK_TOP - TV_STAGE.safe.y, marginBottom: 54 },
  texts: { gap: 24 },
  meta: { ...text.body },
});
