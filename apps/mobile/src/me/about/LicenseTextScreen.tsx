import { useLocalSearchParams } from "expo-router";
import { useTranslation } from "react-i18next";
import { LICENSE_TEXT_TITLES } from "@tentacle-tv/shared/licenses";
import { LICENSE_TEXTS, type LicenseTextId } from "@tentacle-tv/shared/licenses/texts";
import { Title, Txt } from "@/kit";
import { MePage } from "../parts/Page";

/** Le texte complet d'une licence, embarqué dans l'app. */
export function LicenseTextScreen() {
  const { t } = useTranslation("about");
  const { id } = useLocalSearchParams<{ id?: string }>();
  const known = id && id in LICENSE_TEXTS ? (id as LicenseTextId) : null;
  return (
    <MePage title={t("licensesTitle")} bare from={t("licensesTitle")}>
      <Title size="card">{known ? LICENSE_TEXT_TITLES[known] : t("licensesTitle")}</Title>
      {known ? <Txt kind="note" tone="ink2" selectable style={{ marginTop: 16 }}>{LICENSE_TEXTS[known]}</Txt> : null}
    </MePage>
  );
}
