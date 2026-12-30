import { useCallback, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  LICENSE_TEXT_TITLES, componentBlock, componentsFor, licenseTextsFor,
  splitLicenseText, tentacleSourceUrl,
} from "@tentacle-tv/shared/licenses";
import { LICENSE_TEXTS } from "@tentacle-tv/shared/licenses/texts";
import { PLATFORM_TRAITS } from "../../platform/traits";
import type { LicenseReaderModel, SettingsLicenses } from "../../redesign/screens/settings/settingsTypes";

/** Les textes que l'artefact montre, d'abord ; les autres suivent, dans l'ordre du catalogue. */
const FIRST = ["AGPL-3.0", "Apache-2.0", "MIT"] as const;

/** « Apache License 2.0 » se lit en deux temps : le nom, puis sa version. */
const VERSION = / v?(\d+(?:\.\d+)*)$/;

/**
 * La rubrique « Licences » des deux téléviseurs : les composants tiers de la
 * plateforme (trait `licensePlatform`), puis chaque texte qui s'y applique. Le
 * premier, l'AGPL, s'ouvre sur ce qu'elle exige : le copyright, l'absence de
 * garantie, la source au tag `tv-vX.Y.Z` — et la mention qu'exige l'exception
 * App Store de PrismCore. Un document ouvert se découpe en blocs À L'OUVERTURE
 * seulement : rien n'est préparé pour les textes qu'on ne lit pas.
 */
export function useLicensesSettings(version: string) {
  const { t } = useTranslation(["settingsTv", "about"]);
  const platform = PLATFORM_TRAITS.licensePlatform;
  const [reader, setReader] = useState<LicenseReaderModel | null>(null);
  const texts = useMemo(() => {
    const all = licenseTextsFor(platform);
    const first = FIRST.filter((id) => all.includes(id));
    return [...first, ...all.filter((id) => !(first as readonly string[]).includes(id))];
  }, [platform]);

  const licenses = useMemo<SettingsLicenses>(() => ({
    documents: [
      { title: t("licenses.components"), caption: t("licenses.componentsNote") },
      ...texts.map((id) => {
        if (id === "Tentacle-TV-Exceptions") return { title: t("licenses.exceptions"), caption: "" };
        const full = LICENSE_TEXT_TITLES[id];
        const found = VERSION.exec(full)?.[1];
        return { title: full.replace(VERSION, ""), caption: found ? t("licenses.version", { version: id === "AGPL-3.0" ? "3" : found }) : "" };
      }),
    ],
  }), [t, texts]);

  const openLicense = useCallback((index: number) => {
    if (index === 0) {
      setReader({ title: t("licenses.components"), blocks: componentsFor(platform).map(componentBlock) });
      return;
    }
    const id = texts[index - 1];
    if (!id) return;
    const lead = id === "AGPL-3.0"
      ? [t("about:tentacleLicense", { version }), t("about:sourceCodeAt", { url: tentacleSourceUrl(platform, version) }), t("about:licenseTextTv")]
      : [];
    setReader({ title: LICENSE_TEXT_TITLES[id], blocks: [...lead, ...splitLicenseText(LICENSE_TEXTS[id])] });
  }, [t, platform, texts, version]);

  const closeReader = useCallback(() => setReader(null), []);
  return { licenses, reader, openLicense, closeReader };
}
