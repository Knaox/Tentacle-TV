import { memo } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import { PARENTAL_AGES_SECTION, parentalAgeOptionKey } from "@tentacle-tv/tv-core";
import { Chip } from "../../controls/Chip";
import { FocusSection } from "../../focus/FocusSection";
import type { ParentalAgeView } from "./parentalTypes";

/**
 * L'ÂGE MAXIMAL : une ligne de pastilles à choix unique, du plus strict au plus
 * large. Le palier retenu porte la couleur ; OK sur un autre l'enregistre
 * aussitôt.
 *
 * Clés : `parental:age:<palier>` ; section `parental:ages` (entrée : le palier
 * retenu, posée par l'intégration).
 */
export const ParentalAgeSection = memo(function ParentalAgeSection({ age, onAge }: { age: ParentalAgeView; onAge?: (key: string) => void }) {
  const { t } = useTranslation("parentalTv");
  return (
    <FocusSection focusKey={PARENTAL_AGES_SECTION} style={styles.row}>
      {age.options.map((option) => (
        <Chip
          key={option.key}
          focusKey={parentalAgeOptionKey(option.key)}
          label={option.label}
          detail={option.detail}
          selected={option.selected}
          accessibilityLabel={option.selected ? `${option.label}, ${t("age.selected")}` : option.label}
          onPress={onAge ? () => onAge(option.key) : undefined}
        />
      ))}
    </FocusSection>
  );
});

const styles = StyleSheet.create({
  // Une seule ligne, quoi que la table de Jellyfin propose : jamais « Sans limite » seul dessous.
  row: { flexDirection: "row", gap: 16 },
});
