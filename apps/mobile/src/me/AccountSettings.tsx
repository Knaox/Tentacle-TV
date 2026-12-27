import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { sendDeviceSetting } from "@/core/deviceSettings";
import { useConnectivity } from "@/offline/useConnectivity";
import { useAppSession } from "@/session/useAppSession";

/**
 * Les réglages de lecture du COMPTE, lus une fois à l'ouverture et à chaque retour du réseau, sans attendre qu'on ouvre leur page :
 * le moteur en garde la copie dont le lecteur se sert hors ligne, et envoie ce qui a été choisi pendant une panne. La langue du
 * compte, changée sur le web ou la télé, vient avec : l'app la prend, et l'appareil la retient. Ne dessine rien.
 */
export function AccountSettings() {
  const { i18n } = useTranslation();
  const { mode } = useAppSession();
  const { data, reload } = useCoreQuery(mode === null ? null : { domain: "accounts", type: "handheldPlayback" } as const);
  const online = useConnectivity().state === "online";
  const wasOnline = useRef(online);
  useEffect(() => {
    const back = online && !wasOnline.current;
    wasOnline.current = online;
    if (back && mode !== null) void reload();
  }, [online, mode, reload]);
  const told = data?.language;
  useEffect(() => {
    if (!told || i18n.language.startsWith(told)) return;
    void i18n.changeLanguage(told);
    sendDeviceSetting({ setting: "language", value: told });
  }, [told, i18n]);
  return null;
}
