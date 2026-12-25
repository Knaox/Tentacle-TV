/**
 * Parité du CONTRAT DE MUSIQUE DES EXTENSIONS avec le cœur Rust
 * (`core/crates/tentacle-core/src/octave/extension/`) — cas communs
 * `core/parity/octave/extension.cases.json` : le manifeste validé, le
 * fournisseur trouvé, et ce que le client lit des réponses de l'extension
 * (source d'un titre, résultat d'un geste, page de radio, anticipation).
 *
 * Les lectures de réponse sont internes aux appels : le réseau est une
 * doublure qui rend la réponse du cas.
 */
import { beforeAll, describe, vi } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { readPluginMusicManifest, type MusicCapablePlugin, type PrefetchIntent } from "@tentacle-tv/shared/music";
import { findMusicProvider, type MusicProvider } from "./musicProvider";
import { fetchExternalRadioPage, likeExternalTrack, prefetchMusic, resetMusicPrefetchForTests, resolveMusicSource } from "./musicRequests";

const network = vi.hoisted(() => ({ answer: null as unknown, sent: [] as unknown[] }));
vi.mock("../hooks/usePreferences", async (original) => ({
  ...(await original<object>()),
  tentacleApiFetch: async (_url: string, init?: RequestInit) => {
    network.sent.push(init?.body ? JSON.parse(init.body as string) : null);
    return network.answer;
  },
}));

type Ask =
  | { rule: "manifest"; raw: unknown }
  | { rule: "provider"; plugins: unknown }
  | { rule: "source"; raw: unknown; id: string }
  | { rule: "outcome"; raw: unknown }
  | { rule: "radio"; raw: unknown }
  | { rule: "prefetch"; calls: [string[], PrefetchIntent, number][] };

const ROUTES = { search: "/music/search", resolve: "/music/resolve", prefetch: "/music/prefetch", like: "/music/like", radio: "/music/radio" };
const PROVIDER: MusicProvider = { pluginId: "demo", name: "Démo", music: readPluginMusicManifest(ROUTES)! };
const source = (url: unknown = "/flux") => ({ trackKey: "ext:demo:t1", url, origin: "plugin", complete: true });
const many = (count: number) => Array.from({ length: count }, (_, i) => `t${i}`);

const manifest = (name: string, raw: unknown): ParityInput<Ask> => ({ name: `manifeste — ${name}`, input: { rule: "manifest", raw } });
const provider = (name: string, plugins: unknown): ParityInput<Ask> => ({ name: `fournisseur — ${name}`, input: { rule: "provider", plugins } });
const sourceOf = (name: string, raw: unknown, id = "t1"): ParityInput<Ask> => ({ name: `source — ${name}`, input: { rule: "source", raw, id } });
const outcome = (name: string, raw: unknown): ParityInput<Ask> => ({ name: `geste — ${name}`, input: { rule: "outcome", raw } });
const radio = (name: string, raw: unknown): ParityInput<Ask> => ({ name: `radio — ${name}`, input: { rule: "radio", raw } });
const prefetch = (name: string, calls: [string[], PrefetchIntent, number][]): ParityInput<Ask> => ({ name: `anticipation — ${name}`, input: { rule: "prefetch", calls } });

const ALL = { ...ROUTES, playlistAdd: "/m/add", pending: "/m/pending", played: "/m/played", album: "/m/album", artist: "/m/artist", suggest: "/m/suggest", playlist: "/m/playlist", typingPause: "/m/typing", rights: "/m/rights", offline: "/m/offline", moods: "/m/moods", mood: "/m/mood", importRead: "/m/import-read", importTracks: "/m/import_tracks", releases: "/m/releases", playability: "/m/playability" };

const CASES: ParityInput<Ask>[] = [
  manifest("absent", null),
  manifest("un texte", "music"),
  manifest("une liste", [ROUTES]),
  manifest("vide", {}),
  manifest("la recherche sans la source", { search: "/s" }),
  manifest("la source sans la recherche", { resolve: "/r" }),
  manifest("le minimum", { search: "/s", resolve: "/r" }),
  manifest("toutes les routes", ALL),
  manifest("une route inconnue est ignorée", { ...ROUTES, admin: "/music/admin" }),
  manifest("un chemin sans barre", { search: "s", resolve: "/r" }),
  manifest("un chemin réduit à sa barre", { search: "/", resolve: "/r" }),
  manifest("un chemin à double barre", { search: "/a//b", resolve: "/r" }),
  manifest("un chemin qui commence par deux barres", { search: "//a", resolve: "/r" }),
  manifest("un chemin avec un point", { search: "/a.b", resolve: "/r" }),
  manifest("un chemin avec un paramètre", { search: "/a?b=1", resolve: "/r" }),
  manifest("un chemin de 100 caractères après la barre", { search: `/${"a".repeat(100)}`, resolve: "/r" }),
  manifest("un chemin de 101 caractères après la barre", { search: `/${"a".repeat(101)}`, resolve: "/r" }),
  manifest("un chemin qui n'est pas un texte", { search: 4, resolve: "/r" }),
  manifest("une route facultative invalide tombe seule", { ...ROUTES, like: "like", radio: "/ra dio", played: "/ok_1-2/x" }),
  manifest("préparer des albums, avec l'anticipation", { ...ROUTES, prefetchAlbums: true }),
  manifest("préparer des albums, sans l'anticipation", { search: "/s", resolve: "/r", prefetchAlbums: true }),
  manifest("préparer des albums, dit en texte", { ...ROUTES, prefetchAlbums: "true" }),
  manifest("les lots d'import, avec et sans sa route", { ...ROUTES, importTracks: "/i", importBatches: true }),
  manifest("les lots d'import sans la route", { ...ROUTES, importBatches: true }),
  manifest("les listes de la recherche, dans l'ordre du contrat", { ...ROUTES, searchKinds: ["playlists", "tracks", "podcasts", "tracks", 3] }),
  manifest("aucune liste connue", { ...ROUTES, searchKinds: ["podcasts"] }),
  manifest("des listes qui ne sont pas une liste", { ...ROUTES, searchKinds: "tracks" }),
  manifest("les sources d'import, et celles lues en entier", { ...ROUTES, importSources: ["youtube", "apple", "spotify", "tidal"], importReadFirst: ["youtube", "spotify", "deezer"] }),
  manifest("lues en entier sans sources d'import", { ...ROUTES, importReadFirst: ["spotify"] }),
  manifest("lues en entier : aucune de celles qu'elle lit", { ...ROUTES, importSources: ["apple"], importReadFirst: ["spotify"] }),
  manifest("les sorties importées", { ...ROUTES, releaseSources: ["files", "soundcloud", "bandcamp"] }),
  manifest("les noms de section par langue", { ...ROUTES, labels: { fr: "Pas encore dans la bibliothèque", en: "Not in the library yet", FR: "x", fra: "x", e1: "x", de: 4, es: "é".repeat(60), it: "é".repeat(61) } }),
  manifest("des noms de section vides", { ...ROUTES, labels: {} }),
  manifest("des noms de section en liste", { ...ROUTES, labels: ["fr"] }),
  manifest("des noms de section en texte", { ...ROUTES, labels: "fr" }),
  manifest("des noms de section nuls", { ...ROUTES, labels: null }),
  provider("pas de liste", null),
  provider("aucune extension", []),
  provider("une extension sans musique", [{ pluginId: "a", name: "A", configEnabled: true }]),
  provider("une extension de musique pas configurée", [{ pluginId: "a", name: "A", configEnabled: false, music: ROUTES }]),
  provider("la configuration dite en texte ne compte pas", [{ pluginId: "a", name: "A", configEnabled: "true", music: ROUTES }]),
  provider("sans mention de configuration", [{ pluginId: "a", name: "A", music: ROUTES }]),
  provider("un manifeste invalide laisse la place à la suivante", [{ pluginId: "a", name: "A", configEnabled: true, music: { search: "/s" } }, { pluginId: "b", name: "B", configEnabled: true, music: ALL }]),
  provider("la première qui répond au contrat sert", [{ pluginId: "a", name: "A", configEnabled: true, music: ROUTES }, { pluginId: "b", name: "B", configEnabled: true, music: ROUTES }]),
  sourceOf("une source", { sources: [{ externalId: "t1", source: source() }] }),
  sourceOf("celle d'un autre titre", { sources: [{ externalId: "t2", source: source() }] }),
  sourceOf("deux fois le même titre : la dernière", { sources: [{ externalId: "t1", source: source("/a") }, { externalId: "t1", source: source("/b") }] }),
  sourceOf("une source sans adresse ne compte pas", { sources: [{ externalId: "t1", source: source("/a") }, { externalId: "t1", source: source(null) }] }),
  sourceOf("un identifiant qui n'est pas un texte", { sources: [{ externalId: 1, source: source() }] }),
  sourceOf("des entrées nulles", { sources: [null, { externalId: "t1" }, { externalId: "t1", source: null }] }),
  sourceOf("des sources qui ne sont pas une liste", { sources: { t1: source() } }),
  sourceOf("refusé, raison connue", { sources: [], refused: [{ externalId: "t1", reason: "region" }] }),
  sourceOf("refusé, raison inconnue de ce client", { refused: [{ externalId: "t1", reason: "politique" }] }),
  sourceOf("refusé, raison qui n'est pas un texte", { refused: [null, { externalId: "t1", reason: 3 }] }),
  sourceOf("le refus d'un autre titre", { refused: [{ externalId: "t2", reason: "age" }] }),
  sourceOf("une source ET un refus : la source", { sources: [{ externalId: "t1", source: source() }], refused: [{ externalId: "t1", reason: "age" }] }),
  sourceOf("le premier refus compte", { refused: [{ externalId: "t1", reason: "premium" }, { externalId: "t1", reason: "age" }] }),
  sourceOf("un refus passe avant « réessaie plus tard »", { refused: [{ externalId: "t1", reason: "preview" }], retry: { reason: "budget", afterMs: 100 } }),
  sourceOf("réessaie plus tard", { sources: [], retry: { reason: "budget", afterMs: 4_000 } }),
  sourceOf("réessaie tout de suite", { retry: { reason: "budget", afterMs: 0 } }),
  sourceOf("un délai négatif", { retry: { reason: "budget", afterMs: -1 } }),
  sourceOf("un délai en texte", { retry: { reason: "budget", afterMs: "4000" } }),
  sourceOf("une autre raison d'attendre", { retry: { reason: "panne", afterMs: 4_000 } }),
  sourceOf("rien", {}),
  sourceOf("une réponse nulle", null),
  outcome("en attente", { ok: true, state: "pending", operationId: "op1", jellyfinId: null }),
  outcome("déjà dans la bibliothèque", { ok: true, state: "library", jellyfinId: "abc", extra: 1 }),
  outcome("un état inconnu", { ok: true, state: "done" }),
  outcome("un oui dit en texte", { ok: "true", state: "pending" }),
  outcome("refusé, avec sa raison et son message", { ok: false, reason: "quota", message: "Limite du jour atteinte" }),
  outcome("refusé, sans raison", { ok: false }),
  outcome("refusé, raison nulle", { ok: false, reason: null, message: null }),
  outcome("une réponse nulle", null),
  outcome("un texte", "ok"),
  outcome("vide", {}),
  radio("une page et sa suite", { tracks: [{ key: "ext:demo:a", title: "a" }, { key: "ext:demo:b" }], cursor: "page-2_%3D=" }),
  radio("une dernière page", { tracks: [{ key: "ext:demo:a" }] }),
  radio("un jeton qui changerait l'adresse", { tracks: [], cursor: "a&b" }),
  radio("un jeton trop long", { tracks: [], cursor: "a".repeat(2_049) }),
  radio("un jeton à la limite", { tracks: [], cursor: "a".repeat(2_048) }),
  radio("un jeton vide ou qui n'est pas un texte", { tracks: [{ key: "ext:demo:a" }], cursor: 4 }),
  radio("des titres illisibles sont écartés", { tracks: [null, { title: "sans clé" }, { key: 4 }, "x", { key: "ext:demo:a" }], cursor: "" }),
  radio("des titres qui ne sont pas une liste", { tracks: { a: 1 } }),
  radio("une réponse nulle", null),
  prefetch("un survol se redit au bout de 5 s", [[["a", "b"], "hover", 0], [["a", "c"], "hover", 4_999], [["a", "c"], "hover", 5_000], [["a"], "hover", 9_999], [["a"], "hover", 10_000]]),
  prefetch("un appui passe toujours", [[["a"], "press", 0], [["a"], "press", 0], [["a"], "press", 1]]),
  prefetch("des résultats et le suivant : 30 s", [[["a"], "results", 0], [["a"], "next", 10], [["a"], "results", 29_999], [["a"], "next", 30_009], [["a"], "next", 30_010], [["a"], "results", 30_000]]),
  prefetch("des albums passent toujours", [[["al1"], "albums", 0], [["al1"], "albums", 5]]),
  prefetch("rien à signaler", [[[], "hover", 0], [["a"], "hover", 1], [["a"], "hover", 2]]),
  prefetch("au plus 50 par signal", [[many(60), "results", 0], [many(60), "results", 100]]),
  prefetch("la mémoire repart de zéro au-delà de 2 000 signaux", [[many(2_001), "results", 0], [many(3), "results", 100], [many(3), "results", 200]]),
];

const answers = new Map<Ask, unknown>();

async function answer(ask: Ask): Promise<unknown> {
  network.sent.length = 0;
  if (ask.rule === "manifest") return readPluginMusicManifest(ask.raw);
  if (ask.rule === "provider") return findMusicProvider(ask.plugins as MusicCapablePlugin[] | null);
  network.answer = "raw" in ask ? ask.raw : null;
  if (ask.rule === "source") return resolveMusicSource(PROVIDER, ask.id);
  if (ask.rule === "outcome") return likeExternalTrack(PROVIDER, "t1", true);
  if (ask.rule === "radio") return fetchExternalRadioPage(PROVIDER, "t1");
  resetMusicPrefetchForTests();
  return ask.calls.map(([ids, intent, now]) => {
    const before = network.sent.length;
    prefetchMusic(PROVIDER, ids, intent, now);
    return (network.sent[before] as { ids: string[] } | undefined)?.ids ?? [];
  });
}

describe("contrat de musique des extensions — parité", () => {
  beforeAll(async () => {
    for (const { input } of CASES) answers.set(input, (await answer(input)) ?? null);
  });
  parityCases("octave/extension.cases.json", CASES, (input) => answers.get(input));
});
