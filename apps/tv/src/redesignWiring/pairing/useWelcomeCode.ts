import { useCallback, useEffect, useRef, useState } from "react";
import type { RelayStatusResponse } from "@tentacle-tv/api-client";
import { PAIRING_RELAY_URL, buildPairTvLink } from "@tentacle-tv/shared";
import { followRelayRequest, startRelayRequest } from "@tentacle-tv/tv-core";
import { pairingTransport } from "../../auth/pairingTransport";
import { drawSecret, openAttempt, serverIdAt } from "../../auth/quickConnectClient";
import { useRelayPairingCode } from "../../hooks/usePairingCode";
import { TV_PLATFORM_LABEL } from "../../lib/platformLabel";
import type { ShownCode } from "./shownCode";

/** Le temps laissé au relais pour donner son code de connexion rapide : le QR code ne change plus ensuite. */
const OFFER_WAIT_MS = 1500;

/** `settled` : on sait où mène le QR code. */
interface Offer {
  settled: boolean;
  link: string | null;
}
const WAITING: Offer = { settled: false, link: null };
const NONE: Offer = { settled: true, link: null };

/**
 * Le code de l'ACCUEIL : la TV ne connaît aucun serveur. Le code affiché est celui du jumelage, à quatre signes — il
 * marche avec tout serveur, si ancien soit-il —, et il ne change en rien. Le QR code, lui, mène à la meilleure page :
 * - le relais fait la connexion rapide (sa version 2) : « Connecter cet appareil ? », avec le nom de la TV ;
 * - sinon : « Jumeler votre TV », avec ce même code (`tentacle://pair-tv`).
 *
 * Les deux demandes vivent côte à côte : la première autorisée gagne, l'autre s'éteint.
 */
export function useWelcomeCode(active: boolean, onConfirmed: (data: RelayStatusResponse) => void): ShownCode {
  const pairing = useRelayPairingCode(active, onConfirmed);
  const [offer, setOffer] = useState<Offer>(WAITING);
  const [denied, setDenied] = useState(false);
  const [round, setRound] = useState(0);

  const { regenerate: renewPairing } = pairing;
  const latest = useRef({ onConfirmed, renewPairing });
  latest.current = { onConfirmed, renewPairing };

  /** Un nouveau code, pour les deux demandes à la fois : elles expirent ensemble. */
  const renew = useCallback((afterDenial: boolean) => {
    setDenied(afterDenial);
    setOffer(WAITING);
    latest.current.renewPairing();
    setRound((n) => n + 1);
  }, []);

  useEffect(() => {
    if (!active) {
      setDenied(false);
      setOffer(WAITING);
      return undefined;
    }
    const attempt = openAttempt();
    let late = false;
    const timer = setTimeout(() => { late = true; setOffer(NONE); }, OFFER_WAIT_MS);
    void (async () => {
      const claim = drawSecret();
      const poll = drawSecret();
      const relay = pairingTransport(PAIRING_RELAY_URL);
      const request = claim && poll ? await startRelayRequest({ deviceName: TV_PLATFORM_LABEL, claim, poll }, relay) : null;
      if (!attempt.live() || late) return;
      clearTimeout(timer);
      if (!claim || !poll || !request) return setOffer(NONE);
      setOffer({ settled: true, link: request.link });
      const outcome = await followRelayRequest({
        request, claim, poll, relay, serverIdAt,
        deadlineMs: Date.now() + request.expiresInS * 1000,
        callTo: pairingTransport,
        pause: attempt.pause,
        now: Date.now,
      });
      if (!attempt.live()) return;
      if (outcome.kind === "approved" && outcome.serverUrl) {
        latest.current.onConfirmed({ status: "confirmed", serverUrl: outcome.serverUrl, ...outcome.account });
      } else if (outcome.kind === "denied") renew(true);
      else setOffer(NONE);
    })();
    return () => {
      clearTimeout(timer);
      attempt.stop();
    };
  }, [active, round, renew]);

  const shown = offer.settled ? pairing.code : null;
  return {
    ...pairing,
    code: shown,
    loading: !shown && !pairing.failed,
    regenerate: useCallback(() => renew(false), [renew]),
    qrLink: shown && !pairing.expired ? offer.link ?? buildPairTvLink(shown) : undefined,
    denied,
  };
}
