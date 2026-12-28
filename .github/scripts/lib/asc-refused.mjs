// Une version REFUSÉE par Apple, à renvoyer avec un nouveau build.
//
// Sa soumission reste ouverte, en « UNRESOLVED_ISSUES », et il ne peut y en avoir
// qu'une par plateforme : on la reprend. Son élément refusé se marque « corrigé »
// (`resolved`), puis la soumission repart comme une autre. Jusqu'au 28/12/2026 ce
// cas passait pour « déjà en examen » : le run finissait au vert sans rien envoyer.

/** Les éléments d'une soumission qui portent cette version. `include` : sans lui, Apple tait la version liée. */
export async function submissionItemsOf(api, submissionId, versionId) {
  const items = await api('GET', `/v1/reviewSubmissions/${submissionId}/items?include=appStoreVersion&limit=50`);
  return (items.data ?? []).filter((i) => i.relationships?.appStoreVersion?.data?.id === versionId);
}

/**
 * Marque « corrigés » les éléments refusés de cette version. Refuse si le build
 * n'a pas changé depuis le refus : Apple rendrait le même verdict.
 */
export async function resolveRefusedItems(api, { items, buildChanged }, log = console.log) {
  const refused = items.filter((i) => i.attributes?.state === 'REJECTED');
  if (refused.length > 0 && !buildChanged) {
    throw new Error('Apple a refusé cette version avec ce même build : livre d\'abord un build corrigé.');
  }
  for (const item of refused) {
    await api('PATCH', `/v1/reviewSubmissionItems/${item.id}`, {
      data: { type: 'reviewSubmissionItems', id: item.id, attributes: { resolved: true } },
    });
    log(`[review] élément refusé ${item.id} marqué corrigé.`);
  }
}
