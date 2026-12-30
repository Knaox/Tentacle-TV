import { memo, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import { Chip } from "../../controls/Chip";
import { Icon, type IconName } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";

/**
 * Les petites pièces des réglages (« Mue TV », `.split`, `.cap2`, `.pill` de
 * l'artefact). À droite, une seule sorte de ligne : `list/ListRow`. Ce qui
 * l'entoure — le titre du panneau, l'intitulé d'un groupe, une phrase, une
 * ligne qu'on lit sans agir, un choix en pastilles — se cale sur la même marge
 * de texte (`GUTTER`), sans cadre ni carte.
 */

/** La marge de texte d'une ligne (`LIST_ROW.padX`) : tout s'aligne dessus. */
const GUTTER = 26;

/** Le titre d'un panneau, et ce qu'il règle. */
export const PanelTitle = memo(function PanelTitle({ title, note }: { title: string; note?: string }) {
  const skin = useSkin();
  return (
    <View style={styles.title}>
      <Text style={[text.d1, { color: skin.ink }]} numberOfLines={1} adjustsFontSizeToFit minimumFontScale={0.6}>{title}</Text>
      {note ? <Text style={[styles.lead, { color: skin.ink2 }]}>{note}</Text> : null}
    </View>
  );
});

/** L'intitulé d'un groupe de lignes, et sa phrase d'explication. */
export const GroupTitle = memo(function GroupTitle({ title, note }: { title: string; note?: string }) {
  const skin = useSkin();
  return (
    <View style={styles.group}>
      <Text style={[styles.groupText, { color: skin.ink3 }]}>{title}</Text>
      {note ? <Text style={[styles.note, { color: skin.ink3 }]}>{note}</Text> : null}
    </View>
  );
});

/** Une phrase sous un choix : ce qu'il fait, en clair. `strong` : ce qui est retenu. */
export const Hint = memo(function Hint({ children, strong = false }: { children: string; strong?: boolean }) {
  const skin = useSkin();
  return <Text style={[strong ? styles.hintStrong : styles.hint, { color: strong ? skin.ink : skin.ink3 }]}>{children}</Text>;
});

export interface PillChoice {
  key: string;
  label: string;
  selected: boolean;
  focusKey: string;
  /** Un signe dessiné à gauche (la taille d'une carte) ; sans lui, la coche de ce qui est retenu. */
  leading?: ReactNode;
  onPress?: () => void;
}

/** Un choix parmi quelques valeurs, sur une ligne : ce qui est retenu porte la coche et la couleur vive. */
export const PillChoices = memo(function PillChoices({ label, choices }: { label?: string; choices: readonly PillChoice[] }) {
  const skin = useSkin();
  return (
    <View style={styles.choices}>
      {label ? <Text style={[styles.choiceLabel, { color: skin.ink }]}>{label}</Text> : null}
      <View style={styles.pills}>
        {choices.map((choice) => (
          <Chip
            key={choice.key}
            label={choice.label}
            icon={choice.selected && !choice.leading ? "check" : undefined}
            leading={choice.leading}
            selected={choice.selected}
            focusKey={choice.focusKey}
            onPress={choice.onPress}
          />
        ))}
      </View>
    </View>
  );
});

/** « Serveur   http://… » : ce qu'on vient lire. Le dessin d'une ligne, jamais une cible. */
export const InfoLine = memo(function InfoLine({ label, value, icon, compact = false }: {
  label: string;
  value: string;
  icon?: IconName;
  /** Plus basse : une page qui doit tenir sans défiler. */
  compact?: boolean;
}) {
  const skin = useSkin();
  return (
    <View style={[styles.info, compact && styles.infoCompact]}>
      {icon ? <View style={styles.infoIcon}><Icon name={icon} size={35} color={skin.ink} /></View> : null}
      <Text style={[styles.infoLabel, { color: skin.ink }]} numberOfLines={1}>{label}</Text>
      <Text style={[styles.infoValue, { color: skin.ink2 }]} numberOfLines={1}>{value}</Text>
    </View>
  );
});

const styles = StyleSheet.create({
  title: { marginHorizontal: GUTTER, marginBottom: 26, gap: 14 },
  lead: { ...fonts.medium, fontSize: 28, lineHeight: 40, maxWidth: 860 },
  group: { paddingHorizontal: GUTTER, paddingTop: 30, paddingBottom: 10, gap: 4 },
  groupText: { ...fonts.semibold, fontSize: 23, lineHeight: 32 },
  note: { ...fonts.medium, fontSize: 23, lineHeight: 32, maxWidth: 900 },
  hint: { ...fonts.medium, fontSize: 24, lineHeight: 34, marginTop: 16, marginHorizontal: GUTTER, maxWidth: 900 },
  hintStrong: { ...fonts.semibold, fontSize: 26, lineHeight: 36, marginTop: 14, marginHorizontal: GUTTER, maxWidth: 900 },
  choices: { paddingHorizontal: GUTTER, paddingTop: 8, gap: 16 },
  choiceLabel: { ...fonts.semibold, fontSize: 28, lineHeight: 38, marginTop: 10 },
  pills: { flexDirection: "row", flexWrap: "wrap", gap: 16 },
  info: { flexDirection: "row", alignItems: "center", gap: 22, minHeight: 68, paddingHorizontal: GUTTER },
  infoCompact: { minHeight: 50 },
  infoIcon: { opacity: 0.85 },
  infoLabel: { ...fonts.semibold, fontSize: 28, lineHeight: 38, flex: 1 },
  infoValue: { ...fonts.semibold, fontSize: 25, lineHeight: 34, maxWidth: "62%" },
});
