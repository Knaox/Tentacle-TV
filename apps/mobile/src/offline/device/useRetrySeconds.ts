import { useEffect, useState } from "react";

const secondsTo = (at: number | null): number | null => (at === null ? null : Math.max(0, Math.ceil((at - Date.now()) / 1_000)));

/** Les secondes avant la relance que le moteur a prévue ; `null` : aucune. Rien ne bat tant qu'aucune n'est prévue. */
export function useRetrySeconds(at: number | null): number | null {
  const [seconds, setSeconds] = useState(() => secondsTo(at));
  useEffect(() => {
    setSeconds(secondsTo(at));
    if (at === null) return;
    const timer = setInterval(() => setSeconds(secondsTo(at)), 1_000);
    return () => clearInterval(timer);
  }, [at]);
  return seconds;
}
