import { memo } from "react";
import { useTranslation } from "react-i18next";
import { settingsLicenseKey } from "@tentacle-tv/tv-core";
import { ListRow } from "../../list/ListRow";
import { LEAD_WIDTH } from "./AboutPanel";
import { PanelBody, PanelTitle } from "./settingsParts";
import type { SettingsLicenses } from "./settingsTypes";

/**
 * Licences : une phrase, puis une ligne par document — les composants tiers,
 * chaque texte de licence. OK l'ouvre dans le lecteur (`LicenseReader`). C'est
 * la copie qu'exigent la LGPL et l'exception App Store de PrismCore : tout est
 * embarqué, rien ne passe par le réseau.
 */
export const LicensesPanel = memo(function LicensesPanel({ licenses, onOpen }: {
  licenses: SettingsLicenses;
  onOpen?: (index: number) => void;
}) {
  const { t } = useTranslation("settingsTv");
  return (
    <PanelBody>
      <PanelTitle title={t("tabs.licenses")} lead={t("licenses.lead")} gap={14} leadWidth={LEAD_WIDTH} />
      {licenses.documents.map((doc, index) => (
        <ListRow
          key={settingsLicenseKey(index)}
          focusKey={settingsLicenseKey(index)}
          title={doc.title}
          note={doc.caption || undefined}
          chevron
          accessibilityLabel={doc.caption ? `${doc.title}, ${doc.caption}` : doc.title}
          onPress={onOpen ? () => onOpen(index) : undefined}
        />
      ))}
    </PanelBody>
  );
});

