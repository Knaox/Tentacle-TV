import { useState } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import { useTentacleConfig } from "@tentacle-tv/api-client";
import { OptionRow, Title } from "@/kit";
import { Sheet } from "@/kit/shell/sheet/Sheet";
import { GateLink } from "./GateLinks";

const LANGUAGES = [
  { code: "fr", name: "Français" },
  { code: "en", name: "English" },
] as const;

/**
 * Le choix de langue d'avant connexion — il n'y a pas encore de compte où le faire : une ligne discrète, et sa feuille.
 * `tentacle_language` est la clé relue au démarrage.
 */
export function LanguageLine() {
  const { t, i18n } = useTranslation("auth");
  const { storage } = useTentacleConfig();
  const [open, setOpen] = useState(false);
  const current = i18n.language?.startsWith("fr") ? "fr" : "en";
  const choose = (code: string) => {
    void i18n.changeLanguage(code);
    storage.setItem("tentacle_language", code);
    setOpen(false);
  };
  return (
    <>
      <GateLink center before={t("languageLine")} onPress={() => setOpen(true)}>
        {LANGUAGES.find(({ code }) => code === current)!.name}
      </GateLink>
      <Sheet visible={open} onClose={() => setOpen(false)} label={t("interfaceLanguage")}>
        <Title size="card">{t("interfaceLanguage")}</Title>
        <View>
          {LANGUAGES.map(({ code, name }) => (
            <OptionRow key={code} title={name} on={code === current} onPress={() => choose(code)} />
          ))}
        </View>
      </Sheet>
    </>
  );
}
