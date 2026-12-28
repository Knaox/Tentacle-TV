/**
 * Un ordre qui part PENDANT le démarrage (une notification a lancé l'app, l'appareil s'inscrit) : la séance n'est pas encore
 * ouverte, le moteur refuse, et rien ne le redirait. On insiste un peu, puis on renonce : la prochaine ouverture refera. Pur.
 */
const AFTER_MS = [800, 2500, 8000] as const;

export async function insist<R extends { ok: boolean }>(ask: () => Promise<R>, wait: (ms: number) => Promise<void> = pause): Promise<R> {
  let answer = await ask();
  for (const ms of AFTER_MS) {
    if (answer.ok) break;
    await wait(ms);
    answer = await ask();
  }
  return answer;
}

const pause = (ms: number) => new Promise<void>((resolve) => { setTimeout(resolve, ms); });
