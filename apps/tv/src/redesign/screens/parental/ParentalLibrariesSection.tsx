import { memo } from "react";
import { ScrollView, StyleSheet, Text } from "react-native";
import { useTranslation } from "react-i18next";
import { PARENTAL_LIBRARIES_SECTION, parentalLibraryRowKey } from "@tentacle-tv/tv-core";
import { FocusSection } from "../../focus/FocusSection";
import { ListRow } from "../../list/ListRow";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import type { ParentalLibrariesView } from "./parentalTypes";

/**
 * Les BIBLIOTHÈQUES : une case par bibliothèque que le profil verrait sans la
 * famille — cochée, il la voit ; décochée, Jellyfin la lui cache. OK bascule et
 * enregistre aussitôt. La liste défile s'il y en a beaucoup ; la dernière case
 * cochée ne se décoche pas (l'intégration le dit).
 *
 * Clés : `parental:library:<i>` ; section `parental:libraries`.
 */
export const ParentalLibrariesSection = memo(function ParentalLibrariesSection({ libraries, onLibrary }: {
  libraries: ParentalLibrariesView;
  onLibrary?: (id: string) => void;
}) {
  const { t } = useTranslation("parentalTv");
  const skin = useSkin();
  if (libraries.rows.length === 0) return <Text style={[styles.empty, { color: skin.ink2 }]}>{t("libraries.empty")}</Text>;
  return (
    <FocusSection focusKey={PARENTAL_LIBRARIES_SECTION} list style={styles.box}>
      <ScrollView showsVerticalScrollIndicator={false}>
        {libraries.rows.map((row, index) => (
          <ListRow
            key={row.id}
            focusKey={parentalLibraryRowKey(index)}
            icon={row.icon}
            title={row.name}
            checked={row.checked}
            accessibilityLabel={`${row.name}, ${row.checked ? t("libraries.allowed") : t("libraries.hidden")}`}
            onPress={onLibrary ? () => onLibrary(row.id) : undefined}
          />
        ))}
      </ScrollView>
    </FocusSection>
  );
});

const styles = StyleSheet.create({
  // Le texte des lignes sous celui du titre : leur marge déborde à gauche. Bornée : la phrase du pied reste à l'écran.
  box: { marginLeft: -26, maxHeight: 4 * 84 },
  empty: { ...fonts.medium, fontSize: 28, lineHeight: 39.76 },
});
