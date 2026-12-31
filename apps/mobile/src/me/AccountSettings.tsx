import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { sendDeviceSetting } from "@/core/deviceSettings";
import { useAppSession } from "@/session/useAppSession";

/**
 * Les réglages de lecture du COMPTE, lus une fois à l'ouverture, sans attendre qu'on ouvre leur page : le moteur en garde la copie
 * dont le lecteur se sert hors ligne, et envoie ce qui a été choisi pendant une panne. Au retour du réseau, il dit que tout est à
 * relire : cette lecture suit d'elle-même. La langue du compte, changée sur le web ou la télé, vient avec : l'app la prend, et
 * l'appareil la retient. Ne dessine rien.
 */
export function AccountSettings() {
  const { i18n } = useTranslation();
  const { mode } = useAppSession();
  const { data } = useCoreQuery(mode === null ? null : { domain: "accounts", type: "handheldPlayback" } as const);
  const told = data?.language;
  useEffect(() => {
    if (!told || i18n.language.startsWith(told)) return;
    void i18n.changeLanguage(told);
    sendDeviceSetting({ setting: "language", value: told });
  }, [told, i18n]);
  return null;
}
