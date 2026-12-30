import { memo } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import { settingsLicenseKey } from "@tentacle-tv/tv-core";
import { ListRow } from "../../list/ListRow";
import { GroupTitle, Hint, PanelTitle } from "./settingsParts";
import type { SettingsLicenses } from "./settingsTypes";

/**
 * Réglages › Licences : la mention de l'AGPL (copyright, absence de garantie,
 * source de cette version), puis une ligne par document — les composants
 * tiers, chaque texte de licence. OK ouvre le document dans le lecteur
 * (`LicenseReader`). C'est la copie de la licence qu'exigent la LGPL et
 * l'exception App Store de PrismCore : tout est embarqué, rien ne passe par
 * le réseau.
 */
export const LicensesPanel = memo(function LicensesPanel({ licenses, onOpen }: {
  licenses: SettingsLicenses;
  onOpen?: (index: number) => void;
}) {
  const { t } = useTranslation("about");
  return (
    <View>
      <PanelTitle title={t("about:licensesTitle")} note={licenses.statement} />
      <GroupTitle title={t("about:sourceCode")} />
      <Hint strong>{licenses.sourceUrl}</Hint>
      <View style={{ height: 26 }} />
      {licenses.documents.map((doc, index) => (
        <ListRow
          key={doc.title}
          focusKey={settingsLicenseKey(index)}
          title={doc.title}
          note={doc.caption || undefined}
          chevron
          accessibilityLabel={`${doc.title}, ${doc.caption}`}
          onPress={onOpen ? () => onOpen(index) : undefined}
        />
      ))}
    </View>
  );
});
