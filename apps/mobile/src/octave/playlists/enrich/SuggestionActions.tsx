/**
 * Octave mobile — les deux gestes d'une rangée SUGGÉRÉE par « Enrichir » (M-18), avant son « ⋯ » : « Ajouter à la
 * playlist » (seulement si le compte peut y ajouter) et « Ne plus proposer ». 44 pt chacun.
 */

import { memo } from "react";
import { Pressable, StyleSheet } from "react-native";
import { EyeOff, PlusCircle } from "lucide-react-native";
import { useTranslation } from "react-i18next";
import { useOctaveColors } from "../../theme/octaveColors";

interface Props {
  title: string;
  onAdd: (() => void) | null;
  onBlock: () => void;
}

export const SuggestionActions = memo(function SuggestionActions({ title, onAdd, onBlock }: Props) {
  const { t } = useTranslation("music");
  const colors = useOctaveColors();
  return (
    <>
      {onAdd ? (
        <Pressable onPress={onAdd} hitSlop={4} style={styles.button} accessibilityRole="button" accessibilityLabel={`${t("suggestions.enrich.add")} — ${title}`}>
          <PlusCircle size={21} color={colors.accentText} />
        </Pressable>
      ) : null}
      <Pressable onPress={onBlock} hitSlop={4} style={styles.button} accessibilityRole="button" accessibilityLabel={`${t("suggestions.enrich.block")} — ${title}`}>
        <EyeOff size={19} color={colors.textTertiary} />
      </Pressable>
    </>
  );
});

const styles = StyleSheet.create({
  button: { width: 40, height: 44, alignItems: "center", justifyContent: "center" },
});
