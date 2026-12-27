/**
 * Relire le stockage au lancement, sans jamais prendre « pas encore lu » pour « personne ». Au premier lancement qui suit une
 * mise à jour, un téléphone lent y met plus de cinq secondes : l'app s'ouvrait alors sur l'écran de connexion, comme neuve,
 * et le moteur ne démarrait pas de tout ce lancement.
 */

/** Ce qu'on attend avant d'ouvrir quand même. Le poulpe reste à l'écran ; un stockage qui ne répond pas ne le garde pas sans fin. */
export const STORAGE_PATIENCE_MS = 30_000;

/**
 * Rend la main quand le stockage est lu, quand il a échoué, ou à bout de patience. `onRead` est appelé dès qu'il est lu, même
 * après : la session reparaît alors, l'app ouverte. Ne lève jamais.
 */
export async function whenStorageRead(hydrate: () => Promise<void>, onRead: () => void, patience = STORAGE_PATIENCE_MS): Promise<void> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const read = hydrate().then(onRead).catch((error: unknown) => {
    console.warn("[stockage] illisible au lancement :", error instanceof Error ? error.name : "inconnu");
  });
  const enough = new Promise<void>((resolve) => { timer = setTimeout(resolve, patience); });
  await Promise.race([read, enough]);
  clearTimeout(timer);
}
