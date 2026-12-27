import { useTranslation } from "react-i18next";
import { ChoiceRow } from "../parts/ChoiceSheet";

/** Chaque langue sous SON nom : qui cherche l'anglais lit « English ». */
const LANGUAGES = [{ key: "fr", label: "Français" }, { key: "en", label: "English" }] as const;
type Language = (typeof LANGUAGES)[number]["key"];

/** La langue de l'interface, celle du compte : changée ici, elle suit partout (changée ailleurs : `AccountSettings`). */
export function LanguageRow({ onChoose }: { onChoose: (language: Language) => void }) {
  const { t, i18n } = useTranslation("settingsMobile");
  const choose = (language: Language) => {
    void i18n.changeLanguage(language);
    onChoose(language);
  };
  return <ChoiceRow title={t("playback.interfaceLanguage")} options={LANGUAGES} value={i18n.language.startsWith("fr") ? "fr" : "en"} onChange={choose} />;
}
