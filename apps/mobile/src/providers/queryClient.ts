import { notifyManager, QueryClient } from "@tanstack/react-query";

// Chaque nouvelle du cache passait par un minuteur natif (`setTimeout` à zéro), qui fait l'aller-retour par le fil
// d'interface : deux cents par fiche ouverte. Le micro-pas qui suit suffit, et l'écran a sa réponse une image plus tôt.
notifyManager.setScheduler(queueMicrotask);

/** Le cache des requêtes de l'app — un module à part : la session le vide sans passer par React (`session/sessionCache.ts`). */
export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 5 * 60 * 1000,
      gcTime: 30 * 60 * 1000, // aligné avec web — cache plus long pour la home
      retry: 1,
    },
  },
});
