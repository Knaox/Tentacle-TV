import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { PARENTAL_AGES_SECTION, parentalAgeOptionKey } from "@tentacle-tv/tv-core";
import { Icon } from "../../icons/Icon";
import { ListRow } from "../../list/ListRow";
import { colors, text } from "../../theme/tokens";
import { PARENTAL_ROW_HEIGHT, ParentalColumn } from "./ParentalColumn";
import type { ParentalAgeView } from "./parentalTypes";

/**
 * L'ÂGE MAXIMAL : une liste à choix unique, du plus strict au plus large — la
 * même tenue que les bibliothèques d'à côté, et jamais une ligne orpheline
 * quelle que soit la table de Jellyfin (relevé du Testeur A, 16/10 : en
 * pastilles, « Sans limite » passait seul à la ligne). Le palier retenu est
 * coché ; OK sur une ligne l'enregistre aussitôt. Sous la liste, le plafond que
 * Jellyfin appliquera si le compte de rattachement est plus strict.
 *
 * Clés : `parental:age:<palier>` ; section `parental:ages` (entrée : le palier
 * retenu, posée par l'intégration).
 */
export const ParentalAgeSection = memo(function ParentalAgeSection({ age, onAge }: { age: ParentalAgeView; onAge?: (key: string) => void }) {
  const { t } = useTranslation("parentalTv");
  return (
    <ParentalColumn
      focusKey={PARENTAL_AGES_SECTION}
      title={t("age.title")}
      summary={age.summary}
      footer={
        age.ceilingNote ? (
          <View style={styles.ceiling}>
            <Icon name="lock" size={28} color={colors.textTertiary} />
            <Text style={styles.ceilingText}>{age.ceilingNote}</Text>
          </View>
        ) : null
      }
    >
      {age.options.map((option) => (
        <ListRow
          key={option.key}
          focusKey={parentalAgeOptionKey(option.key)}
          title={option.label}
          value={option.detail}
          selected={option.selected}
          trailingIcon={option.selected ? "check" : undefined}
          minHeight={PARENTAL_ROW_HEIGHT}
          accessibilityLabel={option.selected ? `${option.label}, ${t("age.selected")}` : option.label}
          onPress={onAge ? () => onAge(option.key) : undefined}
        />
      ))}
    </ParentalColumn>
  );
});

const styles = StyleSheet.create({
  ceiling: { flexDirection: "row", gap: 12, marginTop: 8 },
  ceilingText: { ...text.small, flexShrink: 1 },
});
