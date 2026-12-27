/** « À l'écoute » : un écran de l'app, au-dessus des deux modes. L'ouvrir depuis les films n'en change pas. */
import { router, type Href } from "expo-router";

export const LISTENING_PATH = "/listening";

/** `navigate`, pas `push` : deux appuis de suite n'en ouvrent qu'une. */
export const openListening = (): void => router.navigate(LISTENING_PATH as Href);
