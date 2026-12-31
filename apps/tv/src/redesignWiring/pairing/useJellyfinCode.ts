import { useCallback, useEffect, useRef, useState } from "react";
import { startQuickConnect, type QuickConnectAttempt } from "@tentacle-tv/api-client";
import type { JellyfinCode } from "../../redesign/screens/pairing/pairingTypes";

/** Jellyfin n'a pas donné de code (il redémarre, le réseau hoquette) : on redemande, sans insister. */
const RETRY_MS = 10_000;

/**
 * Le code Quick Connect d'un Jellyfin, tant que l'étape de la connexion est là : demandé, relevé par le moteur, renouvelé
 * tout seul quand il expire — l'écran le dit. Coupé sur ce serveur, l'écran le dit aussi, et le mot de passe reste.
 * `onAuthorized` : un appareil l'a approuvé, la session est ouverte.
 */
export function useJellyfinCode(baseUrl: string | null, onAuthorized: () => void): JellyfinCode {
  const [code, setCode] = useState<JellyfinCode>({ status: "loading" });
  const latest = useRef(onAuthorized);
  latest.current = onAuthorized;

  const run = useCallback(async (address: string, alive: () => boolean, hold: (attempt: QuickConnectAttempt | null) => void) => {
    let renewed = false;
    while (alive()) {
      const started = await startQuickConnect(address);
      if (!alive()) {
        if (started.ok) started.data.cancel();
        return;
      }
      if (!started.ok && started.code === "quick_connect_disabled") return setCode({ status: "disabled" });
      if (!started.ok) {
        setCode({ status: "unavailable" });
        await new Promise((resolve) => setTimeout(resolve, RETRY_MS));
        continue;
      }
      hold(started.data);
      setCode({ status: "active", code: started.data.code, renewed });
      const outcome = await started.data.outcome;
      hold(null);
      if (!alive()) return;
      if (outcome === "authorized") return latest.current();
      // Expiré, ou refusé par Jellyfin : un code neuf arrive de lui-même.
      renewed = true;
    }
  }, []);

  useEffect(() => {
    if (!baseUrl) return undefined;
    let here = true;
    let attempt: QuickConnectAttempt | null = null;
    setCode({ status: "loading" });
    void run(baseUrl, () => here, (next) => { attempt = next; });
    return () => {
      here = false;
      attempt?.cancel();
    };
  }, [baseUrl, run]);
  return code;
}
