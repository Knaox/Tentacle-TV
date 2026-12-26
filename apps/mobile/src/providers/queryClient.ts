import { QueryClient } from "@tanstack/react-query";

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
