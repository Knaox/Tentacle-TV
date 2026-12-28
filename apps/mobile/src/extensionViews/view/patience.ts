/** Quand redemander à un serveur qui ne répond pas : deux essais rapprochés, puis à ce pas tant que l'écran l'attend. */
export const RETRY_MS = [700, 2000] as const;
export const AGAIN_MS = 8000;
