/**
 * L'appareil NEUF : les demandes au moteur, et l'étape où l'on en est (`joinSteps`). Le code lu ou montré ne vit que
 * dans la demande : ni journal, ni stockage. L'écran quitté, le moteur cesse de demander.
 */
import { useCallback, useEffect, useReducer, useRef } from "react";
import { useCoreEvent } from "@tentacle-tv/api-client";
import { setJellyfinTarget } from "@/auth/entry/jellyfinTarget";
import { getAppSession } from "@/session/appSession";
import { askSession } from "@/session/engineSession";
import { joinStep, READING, type JoinStep } from "./joinSteps";

/** Deux adresses essayées de front, puis la demande : plus long que le délai ordinaire de la porte. */
const JOIN_TIMEOUT_MS = 60_000;

export interface Join {
  step: JoinStep;
  /** Un QR code visé, ou un lien ouvert par le système : le moteur dit ce que c'est. */
  scanned: (text: string) => void;
  /** Le code tapé, devant le serveur réglé. */
  typed: (code: string) => void;
  /** Montrer un code ici. */
  show: () => void;
  /** Revenir au viseur : la demande en cours est abandonnée. */
  read: () => void;
}

/** Sans session, ce qui attend s'arrête ; la session ouverte, il n'y a plus rien à arrêter. */
const cancel = () => {
  if (getAppSession().mode === null) void askSession({ domain: "rapid", type: "cancel" });
};

export function useJoin(serverUrl: string | null): Join {
  const [step, tell] = useReducer(joinStep, READING);
  // Une réponse d'une demande abandonnée ne parle plus à l'écran.
  const turn = useRef(0);
  const busy = useRef(false);
  busy.current = step.kind !== "reading";

  useCoreEvent("rapid", "state", (event) => tell({ type: "state", state: event.state }));
  useEffect(() => () => { turn.current += 1; cancel(); }, []);

  const join = useCallback(async (input: string) => {
    const mine = ++turn.current;
    tell({ type: "join" });
    const answer = await askSession({ domain: "rapid", type: "join", input, serverUrl }, JOIN_TIMEOUT_MS);
    if (turn.current !== mine) return;
    if (!answer.ok) return tell({ type: "refused", said: { refusal: answer.code } });
    // La session s'ouvrira chez un serveur Tentacle : le Jellyfin choisi avant ne doit pas y ramener ensuite.
    setJellyfinTarget(null);
    tell({ type: "joined", joined: answer.data, now: Date.now() });
  }, [serverUrl]);

  const scanned = useCallback(async (text: string) => {
    if (busy.current) return;
    const mine = ++turn.current;
    const answer = await askSession({ domain: "rapid", type: "scan", text });
    if (turn.current !== mine) return;
    if (!answer.ok) return tell({ type: "refused", said: { refusal: answer.code } });
    if (answer.data.outcome === "invite") return join(text);
    tell({ type: "refused", said: { notice: answer.data.outcome } });
  }, [join]);

  const show = useCallback(async () => {
    const mine = ++turn.current;
    tell({ type: "ask" });
    const answer = await askSession({ domain: "rapid", type: "start", serverUrl });
    if (turn.current !== mine) return;
    if (answer.ok) tell({ type: "shown", code: answer.data, now: Date.now() });
    else tell({ type: "refused", said: { refusal: answer.code } });
  }, [serverUrl]);

  const read = useCallback(() => {
    turn.current += 1;
    cancel();
    tell({ type: "read" });
  }, []);

  return { step, scanned: (text) => void scanned(text), typed: (code) => void join(code), show: () => void show(), read };
}
