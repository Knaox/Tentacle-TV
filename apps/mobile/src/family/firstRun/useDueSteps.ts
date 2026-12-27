/**
 * LES ÉTAPES DUES à qui regarde, décidées une fois par profil et par lancement. Le moteur répond pour SA session : au tout
 * début elle n'est pas encore relue, sa réponse ne parle alors de personne et ne décide de rien ; il est redemandé dès
 * qu'elle change. Rien ne se demande avant qu'on ait choisi qui regarde (`whoGate`) : ce serait la réponse d'un autre, ou
 * celle d'un serveur qui ne répondait pas encore. `null` : pas encore tranché.
 */
import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from "react";
import { useCoreEvent } from "@tentacle-tv/api-client";
import type { FirstRunStep } from "@tentacle-tv/core/generated/FirstRunStep";
import { askFamily } from "../askFamily";
import { readWhoGate, subscribeWhoGate } from "../who/whoGate";

/** Au-delà, il ne retient plus l'app : il reviendra au prochain lancement. */
const MAX_WAIT_MS = 6_000;
const NONE: readonly FirstRunStep[] = [];

export function useDueSteps(userId: string | null): readonly FirstRunStep[] | null {
  const [decision, setDecision] = useState<{ subject: string; steps: readonly FirstRunStep[] } | null>(null);
  const wanted = useRef(userId);
  const gate = useSyncExternalStore(subscribeWhoGate, readWhoGate, readWhoGate).phase;
  const decided = decision !== null && decision.subject === userId;

  const settle = useCallback((subject: string, steps: readonly FirstRunStep[]) => {
    if (wanted.current === subject) setDecision((was) => (was?.subject === subject ? was : { subject, steps }));
  }, []);
  const ask = useCallback(async () => {
    const subject = wanted.current;
    if (!subject || readWhoGate().phase !== "closed") return;
    const answer = await askFamily({ domain: "family", type: "firstRun" });
    if (answer.ok && answer.data.subjectId === subject) settle(subject, answer.data.steps);
  }, [settle]);

  useEffect(() => {
    wanted.current = userId;
    void ask();
  }, [userId, gate, ask]);
  const again = useCallback(() => { if (!decided) void ask(); }, [decided, ask]);
  useCoreEvent("session", "changed", again);

  useEffect(() => {
    if (!userId || decided || gate !== "closed") return undefined;
    const timer = setTimeout(() => settle(userId, NONE), MAX_WAIT_MS);
    return () => clearTimeout(timer);
  }, [userId, decided, gate, settle]);

  return decided ? decision.steps : null;
}
