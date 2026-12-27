import { useRef } from "react";
import { useTranslation } from "react-i18next";
import { Sheet } from "@/kit/shell";
import { SkinProvider } from "@/kit";
import { KeepOfflineSheet } from "./KeepOfflineSheet";
import { closeKeepOffline, useKeepOfflineRequest } from "./keepOfflineStore";

/** La feuille « garder » de toute l'app, montée une fois ; elle garde sa demande pendant qu'elle s'en va. */
export function KeepOfflineHost() {
  const { t } = useTranslation("offline");
  const request = useKeepOfflineRequest();
  const last = useRef(request);
  if (request) last.current = request;
  const shown = last.current;
  return (
    <SkinProvider>
      <Sheet face={shown?.skin} visible={request !== null} onClose={closeKeepOffline} label={t("dialogTitle")}>
        {shown ? <KeepOfflineSheet key={`${shown.itemId}:${shown.scope ?? ""}`} request={shown} onClose={closeKeepOffline} /> : null}
      </Sheet>
    </SkinProvider>
  );
}
