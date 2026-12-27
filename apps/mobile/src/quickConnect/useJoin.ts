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
  /** Un QR code visé dans l'app : le moteur dit ce que c'est, et une invitation se rejoint aussitôt. */
  scanned: (text: string) => void;
  /** Un lien ouvert par le système : une invitation montre d'abord où elle connecterait. */
  linked: (link: string) => void;
  /** « Se connecter » à ce serveur-là. */
  accept: () => void;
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

  const look = useCallback(async (text: string, aimed: boolean) => {
    const mine = ++turn.current;
    const answer = await askSession({ domain: "rapid", type: "scan", text });
    if (turn.current !== mine) return;
    if (!answer.ok) return tell({ type: "refused", said: { refusal: answer.code } });
    if (answer.data.outcome === "invite") {
      if (aimed) return join(text);
      const serverUrls = "serverUrls" in answer.data ? (answer.data.serverUrls as string[]) : [];
      // Sans adresse à montrer, on ne suit pas un lien à l'aveugle.
      return tell(serverUrls.length > 0 ? { type: "invited", link: text, serverUrls } : { type: "refused", said: { notice: "unknown" } });
    }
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

  return {
    step,
    scanned: (text) => { if (!busy.current) void look(text, true); },
    linked: (link) => { read(); void look(link, false); },
    accept: () => { if (step.kind === "invited") void join(step.link); },
    typed: (code) => void join(code),
    show: () => void show(),
    read,
  };
}
