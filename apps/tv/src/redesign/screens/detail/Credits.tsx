import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { RowHeader } from "../../rows/RowHeader";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { CREDIT, type CreditLine } from "./creditLines";
import { CREDIT_LINE, DETAIL_LEFT } from "./detailLayout";
import { READABLE } from "../../text/readable";

/**
 * Le générique composé comme sur une affiche (artefact « Mue TV », `.bill`) :
 * « un film de Ian Hubert », « avec Derek de Lint… », « musique Joram Letwory »
 * — le métier en petit, maigre, contre les noms en très grand. Du TEXTE :
 * personne n'y prend le focus, une télécommande n'a rien à y faire. Une
 * personne s'ouvre par la recherche.
 */
export const Credits = memo(function Credits({ lines }: { lines: CreditLine[] }) {
  const { t } = useTranslation();
  const { ink, ink3 } = useSkin();
  if (lines.length === 0) return null;
  return (
    <View {...READABLE} accessibilityRole="text">
      <RowHeader title={t("media:credits")} inset={DETAIL_LEFT} />
      {lines.map((line, index) => (
        <View key={index} style={styles.line}>
          {line.groups.map((group, at) => (
            <View key={at} style={styles.group}>
              <Text style={[styles.label, { color: ink3 }]} numberOfLines={1}>{group.label}</Text>
              {group.names.map((name) => (
                <Text key={name} style={[styles.name, { color: ink }]} numberOfLines={1}>{name}</Text>
              ))}
            </View>
          ))}
        </View>
      ))}
    </View>
  );
});

const styles = StyleSheet.create({
  line: { height: CREDIT_LINE, flexDirection: "row", alignItems: "baseline", gap: CREDIT.gap - 2, paddingLeft: DETAIL_LEFT },
  group: { flexDirection: "row", alignItems: "baseline", gap: CREDIT.gap - 2 },
  // Un point plus bas que la ligne de base d'iOS, et resserré : l'axe optique de l'artefact à 32 points.
  label: { ...fonts.displayThin, fontSize: CREDIT.labelSize, letterSpacing: -0.22, lineHeight: 40, top: 1, minWidth: CREDIT.label, marginRight: CREDIT.labelGap - CREDIT.gap + 2, textAlign: "right" },
  name: { ...fonts.displayHeading, fontSize: CREDIT.name, lineHeight: 67, paddingHorizontal: CREDIT.pad, marginLeft: -CREDIT.pull, marginRight: 0.9 },
});
