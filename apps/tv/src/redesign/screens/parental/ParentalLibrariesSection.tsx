import { memo } from "react";
import { StyleSheet, Text } from "react-native";
import { useTranslation } from "react-i18next";
import { PARENTAL_LIBRARIES_SECTION, parentalLibraryRowKey } from "@tentacle-tv/tv-core";
import { ListRow } from "../../list/ListRow";
import { text } from "../../theme/tokens";
import { PARENTAL_ROW_HEIGHT, ParentalColumn } from "./ParentalColumn";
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
  const empty = libraries.rows.length === 0;
  return (
    <ParentalColumn focusKey={empty ? undefined : PARENTAL_LIBRARIES_SECTION} title={t("libraries.title")} summary={libraries.summary}>
      {empty ? <Text style={styles.empty}>{t("libraries.empty")}</Text> : null}
      {libraries.rows.map((row, index) => (
        <ListRow
          key={row.id}
          focusKey={parentalLibraryRowKey(index)}
          icon={row.icon}
          title={row.name}
          checked={row.checked}
          minHeight={PARENTAL_ROW_HEIGHT}
          accessibilityLabel={`${row.name}, ${row.checked ? t("libraries.allowed") : t("libraries.hidden")}`}
          onPress={onLibrary ? () => onLibrary(row.id) : undefined}
        />
      ))}
    </ParentalColumn>
  );
});

const styles = StyleSheet.create({
  empty: { ...text.body, marginLeft: 26, marginTop: 8 },
});
