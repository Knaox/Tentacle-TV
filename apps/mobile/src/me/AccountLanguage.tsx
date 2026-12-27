import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { sendDeviceSetting } from "@/core/deviceSettings";
import { useAppSession } from "@/session/useAppSession";

/** La langue du compte, changée sur le web ou la télé : l'app la prend, et l'appareil la retient pour l'ouverture suivante. Ne dessine rien. */
export function AccountLanguage() {
  const { i18n } = useTranslation();
  const { mode } = useAppSession();
  const { data } = useCoreQuery(mode === null ? null : { domain: "accounts", type: "prefRead", document: "language" } as const);
  const told = (data?.value as { language?: unknown } | null | undefined)?.language;
  useEffect(() => {
    if (typeof told !== "string" || told === "" || i18n.language.startsWith(told)) return;
    void i18n.changeLanguage(told);
    sendDeviceSetting({ setting: "language", value: told });
  }, [told, i18n]);
  return null;
}
