import { useEffect, useRef } from "react";
import { AppState } from "react-native";
import { SILENCE_IDLE, silenceAsked, silenceClosed, silenceDueIn, silenceRestarted, silenceSince } from "@tentacle-tv/tv-core";
import { watchServerAnswers } from "../lib/serverAnswers";

/**
 * Le silence du serveur (règle : tv-core `session/serverSilence`), compté sur
 * les demandes qui lui partent et leurs réponses (`lib/serverAnswers`).
 * `onSilence` reçoit depuis quand il dure, et se rappelle tant qu'il dure. Au
 * retour au premier plan, le compte repart : les minuteries dormaient, le
 * réseau se réveille à peine.
 */
export function useServerSilence(serverUrl: string | null, onSilence: (since: number) => void): void {
  const latest = useRef(onSilence);
  latest.current = onSilence;
  useEffect(() => {
    if (!serverUrl) return undefined;
    let state = SILENCE_IDLE;
    let timer: ReturnType<typeof setTimeout> | null = null;
    const arm = () => {
      if (timer) clearTimeout(timer);
      const due = silenceDueIn(state, Date.now());
      timer = due === null ? null : setTimeout(fire, due);
    };
    const fire = () => {
      timer = null;
      const since = silenceSince(state);
      if (since === null) return;
      if (silenceDueIn(state, Date.now()) === 0) {
        latest.current(since);
        state = silenceRestarted(state, Date.now());
      }
      arm();
    };
    const stop = watchServerAnswers({
      asked(url, at) {
        if (!url.startsWith(serverUrl)) return;
        state = silenceAsked(state, at);
        arm();
      },
      closed(url, answered) {
        if (!url.startsWith(serverUrl)) return;
        state = silenceClosed(state, Date.now(), answered);
        arm();
      },
    });
    const active = AppState.addEventListener("change", (next) => {
      if (next !== "active") return;
      state = silenceRestarted(state, Date.now());
      arm();
    });
    return () => {
      if (timer) clearTimeout(timer);
      stop();
      active.remove();
    };
  }, [serverUrl]);
}
