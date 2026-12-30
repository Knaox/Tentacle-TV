import { memo } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { BACK_TOP, BackButton } from "../../controls/BackButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import { GiantTitle } from "../detail/GiantTitle";

/**
 * L'en-tête de Parcourir : la croix Retour en haut à gauche (la sortie se
 * VOIT, parité LG — `BackButton`, la même partout), puis le NOM en géant — une
 * personne, un genre, un studio —, et dessous, en une phrase, ce que c'est et
 * combien de titres. Une personne garde son portrait, à gauche de son nom ; un
 * genre et un studio n'ont que leur nom.
 *
 * Clé de focus : `browse:back`. Clé de groupe : `browse:header` — l'en-tête
 * entier, sur toute la largeur : « haut » depuis n'importe quelle affiche de la
 * première rangée y trouve la croix, même loin d'elle.
 */

export type BrowseKind = "person" | "genre" | "studio";

export interface BrowseHeaderProps {
  kind: BrowseKind;
  /** Filmographie, Genre, Studio. */
  kicker: string;
  name: string;
  meta?: string;
  portraitUri?: string;
  /** Initiales quand la personne n'a pas de portrait. */
  initials?: string;
  /** La colonne s'arrête à la mascotte d'une page vide. */
  narrow?: boolean;
  onBack?: () => void;
}

const PORTRAIT = TV_STAGE.card.person.size;
const NAME_MAX = 200;
const WIDTH = 1920 - TV_STAGE.contentLeft - TV_STAGE.safe.x;
/** Ce que la mascotte d'une page vide laisse au texte. */
const NARROW_WIDTH = 900;
const GAP = 44;

function Portrait({ uri, initials }: { uri?: string; initials?: string }) {
  const { bg3, ink } = useSkin();
  return (
    <View style={[styles.portrait, { backgroundColor: bg3 }]}>
      {uri ? (
        <Image source={{ uri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} />
      ) : (
        <Text style={[styles.initials, { color: ink }]}>{initials}</Text>
      )}
    </View>
  );
}

export const BrowseHeader = memo(function BrowseHeader({ kind, kicker, name, meta, portraitUri, initials, narrow = false, onBack }: BrowseHeaderProps) {
  const { ink2 } = useSkin();
  const person = kind === "person";
  const column = narrow ? NARROW_WIDTH : WIDTH;
  return (
    <FocusGroup focusKey="browse:header" style={styles.header}>
      <View style={styles.back}>
        <BackButton focusKey="browse:back" onPress={onBack} />
      </View>
      <View style={styles.identity}>
        {person ? <Portrait uri={portraitUri} initials={initials} /> : null}
        <View style={styles.texts}>
          <GiantTitle title={name} max={NAME_MAX} width={person ? column - PORTRAIT - GAP : column} />
          <Text style={[styles.meta, { color: ink2 }]} numberOfLines={narrow ? 2 : 1}>{meta ? `${kicker} · ${meta}` : kicker}</Text>
        </View>
      </View>
    </FocusGroup>
  );
});

const styles = StyleSheet.create({
  header: { marginBottom: 48 },
  // La grille commence à la marge du haut : la croix descend à sa place commune.
  back: { alignSelf: "flex-start", marginTop: BACK_TOP - TV_STAGE.safe.y, marginBottom: 54 },
  identity: { flexDirection: "row", alignItems: "center", gap: GAP },
  portrait: { width: PORTRAIT, height: PORTRAIT, borderRadius: PORTRAIT / 2, overflow: "hidden", alignItems: "center", justifyContent: "center" },
  initials: { ...fonts.displayMid, fontSize: 64 },
  texts: { flex: 1, gap: 24 },
  meta: { ...text.body },
});
