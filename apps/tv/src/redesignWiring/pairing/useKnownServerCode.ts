import { useCallback, useEffect, useReducer, useRef, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { useTentacleConfig } from "@tentacle-tv/api-client";
import { buildPairTvLink } from "@tentacle-tv/shared";
import { NO_CODE, codeViewAfter, runServerCode } from "@tentacle-tv/tv-core";
import { pairingTransport } from "../../auth/pairingTransport";
import { drawSecret, openAttempt, quickConnectOffered } from "../../auth/quickConnectClient";
import { PAIRING_CODE_TTL, useServerPairingCode, type PairedAccount } from "../../hooks/usePairingCode";
import { TV_PLATFORM_LABEL } from "../../lib/platformLabel";
import { useSecondsLeft, type ShownCode } from "./shownCode";

/**
 * Le code d'un serveur CONNU (son adresse vient d'être vérifiée) : la connexion rapide s'il la déclare — six chiffres, et
 * un QR code qui ouvre l'app mobile sur la question « Connecter cet appareil ? » —, sinon son code de jumelage à quatre
 * signes, comme avant. Un serveur d'avant, une fonction coupée, une TV qui ne sait pas tirer de secret : le jumelage.
 *
 * L'enchaînement est celui de tv-core (`runServerCode`) ; ce crochet ne fait que le lancer et l'arrêter.
 */
export function useKnownServerCode(active: boolean, onConfirmed: (account: PairedAccount) => void): ShownCode {
  const { storage } = useTentacleConfig();
  const queryClient = useQueryClient();
  const [source, setSource] = useState<"quickConnect" | "pairing">("quickConnect");
  const [round, setRound] = useState(0);
  const [view, emit] = useReducer(codeViewAfter, NO_CODE);
  const pairing = useServerPairingCode(active && source === "pairing", onConfirmed);
  const confirm = useRef(onConfirmed);
  confirm.current = onConfirmed;

  useEffect(() => {
    if (!active) {
      // L'étape quittée, le prochain serveur se repose la question.
      setSource("quickConnect");
      return undefined;
    }
    if (source !== "quickConnect") return undefined;
    const attempt = openAttempt();
    emit({ type: "asked" });
    void (async () => {
      const offered = await quickConnectOffered(queryClient);
      const end = !attempt.live() || !offered
        ? { kind: "unsupported" as const }
        : await runServerCode({
            deviceName: TV_PLATFORM_LABEL,
            drawSecret,
            call: pairingTransport(storage.getItem("tentacle_server_url") ?? ""),
            pause: attempt.pause,
            now: Date.now,
            emit: (event) => { if (attempt.live()) emit(event); },
          });
      if (!attempt.live()) return;
      if (end.kind === "approved") confirm.current(end.account);
      else if (end.kind === "unsupported") setSource("pairing");
    })();
    return attempt.stop;
  }, [active, source, round, queryClient, storage]);

  const shown = view.phase === "active" ? view.code : null;
  const remaining = useSecondsLeft(shown, view.lifetimeS || PAIRING_CODE_TTL);
  const regenerate = useCallback(() => setRound((n) => n + 1), []);

  if (source === "pairing") {
    return { ...pairing, qrLink: pairing.code && !pairing.expired ? buildPairTvLink(pairing.code) : undefined };
  }
  const expired = view.phase === "expired" || (shown !== null && remaining <= 0);
  return {
    code: view.code,
    remaining: expired ? 0 : remaining,
    expired,
    loading: view.phase === "loading",
    failed: view.phase === "failed",
    regenerate,
    qrLink: expired ? undefined : view.link ?? undefined,
    denied: view.denied,
  };
}
