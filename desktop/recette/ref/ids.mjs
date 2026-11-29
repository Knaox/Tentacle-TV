// Les identifiants du BANC dont les routes ont besoin (bibliothèques, film, série, épisode, personne, collection,
// album…) — lus chez le Jellyfin de banc avec la séance gardée, jamais écrits dans le dépôt.
const JELLYFIN = process.env.BANC_JF_URL ?? "http://127.0.0.1:5449";

export async function resolveIds(session) {
  const uid = session.user.Id;
  const get = async (path) => {
    const response = await fetch(`${JELLYFIN}${path}`, { headers: { "X-Emby-Token": session.token } });
    return response.ok ? response.json() : {};
  };
  const first = async (query) => (await get(`/Items?userId=${uid}&Recursive=true&Limit=1&${query}`)).Items?.[0] ?? null;
  const views = (await get(`/UserViews?userId=${uid}`)).Items ?? [];
  const view = (name) => views.find((v) => v.Name === name)?.Id ?? null;
  const serie = await first("IncludeItemTypes=Series&SearchTerm=Breaking%20Bad");
  const passages = await first("IncludeItemTypes=Series&SearchTerm=Banc%20Passages");
  const seasons = serie ? (await get(`/Shows/${serie.Id}/Seasons?userId=${uid}`)).Items ?? [] : [];
  const episodes = serie ? (await get(`/Shows/${serie.Id}/Episodes?userId=${uid}&Limit=3`)).Items ?? [] : [];
  const passageEpisodes = passages ? (await get(`/Shows/${passages.Id}/Episodes?userId=${uid}&Limit=3`)).Items ?? [] : [];
  const film = await first("IncludeItemTypes=Movie&SearchTerm=Metropolis&Fields=People");
  const person = film?.People?.[0] ?? (await get(`/Persons?userId=${uid}&Limit=1`)).Items?.[0] ?? null;
  const albums = (await get(`/Items?userId=${uid}&Recursive=true&IncludeItemTypes=MusicAlbum&SortBy=SortName`)).Items ?? [];
  const artists = (await get(`/Artists/AlbumArtists?userId=${uid}`)).Items ?? [];
  const playlist = await first("IncludeItemTypes=Playlist");
  return {
    libFilms: view("Films"), libFilmsBanc: view("Films banc"), libMixte: view("Mixte"), libSeries: view("Séries"),
    libPassages: view("Passages"), libCollections: view("Collections"), libMusique: view("Musique"),
    film: film?.Id ?? null, filmCharge: (await first("IncludeItemTypes=Movie&SearchTerm=Charge"))?.Id ?? null,
    filmBanc: (await first("IncludeItemTypes=Movie&SearchTerm=Aube%20Brume"))?.Id ?? (await first(`IncludeItemTypes=Movie&ParentId=${view("Films banc")}`))?.Id ?? null,
    serie: serie?.Id ?? null, season: seasons.find((s) => s.IndexNumber === 1)?.Id ?? seasons[0]?.Id ?? null,
    episode: episodes[0]?.Id ?? null, serieBebop: (await first("IncludeItemTypes=Series&SearchTerm=Cowboy%20Bebop"))?.Id ?? null,
    passageEpisode: passageEpisodes[0]?.Id ?? null, passageLastEpisode: passageEpisodes.at(-1)?.Id ?? null,
    person: person?.Id ?? null, boxset: (await first("IncludeItemTypes=BoxSet"))?.Id ?? null,
    album: albums[0]?.Id ?? null, albumBare: albums.find((a) => a.Name === "Sans Image")?.Id ?? null,
    artist: artists[0]?.Id ?? null, playlist: playlist?.Id ?? null,
    // D-19 : un épisode qui a un trickplay réel (le premier de la liste de Jellyfin).
    trickplayEpisode: ((await get(`/Items?userId=${uid}&Recursive=true&IncludeItemTypes=Episode&Fields=Trickplay&Limit=200`)).Items ?? []).find((e) => e.Trickplay && Object.keys(e.Trickplay).length)?.Id ?? null,
  };
}
