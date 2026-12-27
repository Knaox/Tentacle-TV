/**
 * Les requêtes qui interrogent le MOTEUR, pas le réseau. Sans ces options, TanStack les met en pause hors ligne : elles ne
 * se résoudraient jamais, justement quand elles servent.
 */
export const LOCAL_QUERY = { networkMode: "always", retry: false } as const;
