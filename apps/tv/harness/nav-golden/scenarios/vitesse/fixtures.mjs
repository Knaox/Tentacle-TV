// Les jeux du banc de VITESSE d'Android TV (`harness/android-burst/gestes.mjs`) —
// aucun scénario de navigation ici.

const FILMS = 1200;

/** Un identifiant Jellyfin stable (32 signes hexadécimaux) pour la énième copie d'un titre. */
const copyId = (id, copy) => `${copy.toString(16).padStart(4, "0")}${id.slice(4)}`;

/**
 * Une GRANDE bibliothèque : 1 200 films, des copies de ceux de l'instantané —
 * chacune son identifiant, donc sa propre affiche à charger et à décoder, comme
 * dans une vraie bibliothèque. Ses genres en font une vingtaine de rangées, les
 * plus grosses de plusieurs centaines de titres.
 */
function largeLibrary(data) {
  const films = Object.values(data.snapshot.items).map((entry) => entry.item).filter((item) => item.Type === "Movie" && data.snapshot.items[item.Id].images?.Primary);
  const ids = films.map((item) => item.Id);
  for (let copy = 1; ids.length < FILMS; copy++) {
    for (const film of films) {
      if (ids.length >= FILMS) break;
      const id = copyId(film.Id, copy);
      data.addItem({ from: film.Id, id, Name: `${film.Name} ${copy + 1}`, SortName: `${film.SortName ?? film.Name} ${copy + 1}` });
      ids.push(id);
    }
  }
  const libraries = data.libraries().map((library) => ({ ...library, ...(library.collectionType === "movies" ? { items: ids } : {}) }));
  data.setLibraries(libraries);
}

export default {
  "grande-bibliotheque": { description: `« Films » compte ${FILMS} titres`, apply: largeLibrary },
};
