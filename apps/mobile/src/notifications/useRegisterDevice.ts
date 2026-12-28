import { useCallback } from "react";
import { Platform } from "react-native";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import { registerForPushToken } from "@/services/pushNotifications";
import { insist } from "./insist";

/** Dit au serveur où joindre cet appareil. Sans autorisation, sur un simulateur ou en direct : rien à dire, et rien ne se voit. */
export function useRegisterDevice(): () => Promise<void> {
  return useCallback(async () => {
    const token = await registerForPushToken();
    const door = token ? await whenCoreDoorSettled() : null;
    // Au démarrage, la séance n'est peut-être pas encore ouverte : perdue, l'inscription attendrait le lancement suivant.
    if (door && token) await insist(() => askCore(door, { domain: "accounts", type: "handheldPushRegister", token, platform: Platform.OS === "android" ? "android" : "ios" }));
  }, []);
}
