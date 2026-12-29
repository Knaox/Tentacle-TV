/** Une salle, un fil, une pile : de quoi dessiner chaque état. Les titres et leurs images sont ceux du banc commun. */
import type { WtAffinityView } from "@tentacle-tv/core/generated/WtAffinityView";
import type { WtChatView } from "@tentacle-tv/core/generated/WtChatView";
import type { WtHallWords } from "@tentacle-tv/core/generated/WtHallWords";
import type { WtPlace } from "@tentacle-tv/core/generated/WtPlace";
import type { WtSessionView } from "@tentacle-tv/core/generated/WtSessionView";
import type { WtThreadRow } from "@tentacle-tv/core/generated/WtThreadRow";
import type { RoomViews } from "@/watchTogether/session/roomStore";

const JELLYFIN = "http://127.0.0.1:6200";
const poster = (id: string) => `${JELLYFIN}/Items/${id}/Images/Primary?maxWidth=600`;
const SPRITE = "1b11542c6c605dc93592c2b1bd21ac22";
const LONG = "1628d1a52f15ac947e20d95bde62219b";
const NIGHT = "38e379b6a3b6d78e9e181992a60006e4";
const DECK = [
  ["f9e18ebff97bcc5189eac9f2e14e712e", "Rashōmon", 1950, "Drame"], ["92cc40e9b72014f8649dd79966104661", "Sueurs froides", 1958, "Thriller"], ["710eae6a40c595d251815b5035358c10", "Metropolis", 1927, "Science-fiction"],
] as const;
export const FILM_PICTURE = `${JELLYFIN}/Items/${SPRITE}/Images/Backdrop?maxWidth=1280`;

const place = (userId: string, name: string, stateKey: string | null, change: Partial<WtPlace> = {}): WtPlace => ({
  userId, name, isSelf: false, isHost: false, status: "none", stateKey, face: { color: "#7c3aed", initial: name[0] ?? "" }, invited: false, away: false, canKick: true, ...change,
});
const me = place("moi", "Nora", null, { isSelf: true, isHost: true, canKick: false });
const FOUR = [me, place("malo", "Malo", "seatReady"), place("ines", "Inès", "seatReady"), place("theo", "Théophile-Alexandre", "seatInvited", { invited: true, away: true, canKick: false })];
const CROWD = [...FOUR, ...["Lou", "Samira", "Ada", "Maximilien-Baptiste"].map((name, i) => place(name, name, i === 1 ? "seatLoading" : i === 2 ? "seatCantPlay" : "watching", { status: i === 2 ? "error" : "watching" }))];

const WORDS: WtHallWords = { alone: false, rejoins: false, program: "hallWaiting", empty: "hallAskTogether", start: "hallStart", closed: "hallClosedHint" };
const ALONE: WtHallWords = { ...WORDS, alone: true, program: "hallWaitingAlone", empty: "hallAskAlone", start: "startPlayback" };
const REJOIN: WtHallWords = { ...WORDS, rejoins: true, program: "roomHint", start: "hallRejoin" };

const session = (places: WtPlace[], itemId: string | null, change: Partial<WtSessionView> = {}): WtSessionView => ({
  transport: "tentacle", selfId: "moi", selfName: "Nora", room: { groupId: "g", itemId, members: places.filter((one) => !one.invited).map(({ userId }) => ({ userId })) } as unknown as WtSessionView["room"],
  invites: [], pendingInvites: [], pendingFaces: [], elsewhere: null, isInGroup: true, isHost: true, access: "full", mayJoin: true, mayCreate: true, mayInvite: true, titleAction: "invite", memberRows: [], memberFaces: [],
  waiting: null, elsewhereLabel: null, waitingItemId: itemId, waitingHidden: false, choiceWaits: false, places, shownItemId: itemId, live: false, hall: places.length > 1 ? WORDS : ALONE, ...change,
});
const closed = (change: Partial<WtSessionView> = {}) => session([], null, { room: null, isInGroup: false, isHost: false, mayInvite: false, titleAction: "create", ...change });
const INVITES = [{ inviteId: "i1", groupId: "g2", fromUserId: "malo", fromUsername: "Malo", itemId: SPRITE, itemName: "Sprite Fright" }, { inviteId: "i2", groupId: "g3", fromUserId: "ines", fromUsername: "Inès", itemId: null, itemName: null }];

const line = (id: string, userId: string, username: string, text: string, first: boolean, last: boolean, emojiOnly = false): WtThreadRow => ({
  message: { id, userId, username, text, at: 0 }, isSelf: userId === "moi", isAdmin: false, first, last, emojiOnly,
});
const THREAD = [
  line("1", "malo", "Malo", "J'ai le pop-corn", true, true), line("2", "ines", "Inès", "C'est celui avec les champignons ?", true, false), line("3", "ines", "Inès", "Je ne veux pas avoir peur ce soir, hein, la dernière fois j'ai dormi la lumière allumée", false, true),
  line("4", "moi", "Nora", "Oui, et ils ne sont pas contents", true, false), line("5", "moi", "Nora", "Promis, c'est drôle", false, true), line("6", "theo", "Théophile-Alexandre", "J'arrive", true, false), line("7", "theo", "Théophile-Alexandre", "🍿🍄", false, true, true),
];
const chat = (rows: WtThreadRow[], change: Partial<WtChatView> = {}): WtChatView => ({
  groupId: "g", rows, firstUnreadId: null, unread: 0, open: false, toasts: [], bursts: [], typing: null, quickReactions: ["😂", "❤️", "🔥", "😮", "👍", "😭"], held: 0, messageMax: 500, ...change,
});

const member = (userId: string, name: string, judged: number | null) => ({ userId, name, hasAvatar: false, face: { color: "#7c3aed", initial: name[0] ?? "" }, isSelf: userId === "moi", judged });
const affinity = (screen: WtAffinityView["screen"]): WtAffinityView => ({
  available: true, alone: false, participant: true, open: true, screen, notice: null, pill: null, answering: null,
  state: screen === "kinds" ? null : { sessionId: 1, seq: 1, kind: "movie", startedBy: "moi", startedAt: 0, deckSize: 28, participants: [], proposals: [] },
  proposal: screen === "match" ? { key: "movie:1", itemId: SPRITE, mediaType: "movie", title: "Sprite Fright", year: 2021, likedBy: ["moi", "malo", "ines"], at: 0 } : null,
  proposalPoster: null, proposalNames: "Malo et Inès", proposalWithYou: true,
  members: [member("moi", "Nora", 6), member("malo", "Malo", 14), member("ines", "Inès", 9), member("theo", "Théophile", null)],
  deck: { cards: DECK.map(([id, title, year, genre]) => ({ key: id, mediaType: "movie", tmdbId: 0, title, year, genres: [genre], voteAverage: null, posterUrl: poster(id), jellyfinItemId: id, reason: null })), loading: false, error: false, empty: false, canUndo: true, saveFailed: false },
  kinds: { counts: { movie: 28, series: 3, anime: 0, resume: ["series"] }, failed: false, problem: null, busy: null },
});

const STATES: Record<string, () => Partial<RoomViews>> = {
  hall: () => ({ session: session(FOUR, SPRITE), chat: chat(THREAD, { unread: 2 }) }),
  crowd: () => ({ session: session(CROWD, LONG, { waitingItemId: null, live: true, hall: REJOIN }), chat: chat(THREAD) }),
  night: () => ({ session: session([me], NIGHT) }),
  ask: () => ({ session: session([me], null) }),
  closed: () => ({ session: closed() }),
  invites: () => ({ session: closed({ invites: INVITES }) }),
  inbox: () => ({ session: closed({ invites: INVITES }) }),
  elsewhere: () => ({ session: closed({ elsewhere: { groupId: "g", hostUsername: "Malo", itemId: null, memberCount: 3, deviceCount: 1 }, elsewhereLabel: { key: "elsewhereActiveWithHost", params: { name: "Malo" } }, hall: { ...ALONE, closed: "hallElsewhereHint" } }) }),
  joinOnly: () => ({ session: closed({ mayCreate: false, hall: { ...ALONE, closed: "joinOnlyHint" } }) }),
  chat: () => ({ session: session(FOUR, SPRITE), chat: chat(THREAD, { firstUnreadId: "4", typing: { key: "typingOne", params: { name: "Malo" } }, bursts: [{ id: "b", username: "Malo", emoji: "🔥", count: 7, lastKey: "k", lane: 0 }] }) }),
  quiet: () => ({ session: session(FOUR, SPRITE), chat: chat([]) }),
  kinds: () => ({ session: session(FOUR, SPRITE), affinity: affinity("kinds") }),
  deck: () => ({ session: session(FOUR, SPRITE), affinity: affinity("deck") }),
  match: () => ({ session: session(FOUR, SPRITE), affinity: affinity("match") }),
  film: () => ({ session: session(FOUR, SPRITE, { waiting: { key: "waitingForMember", params: { name: "Théophile-Alexandre" } } }), chat: chat(THREAD, { toasts: [THREAD[1]!.message, THREAD[2]!.message], bursts: [{ id: "b", username: "Malo", emoji: "🔥", count: 7, lastKey: "k", lane: 0 }] }) }),
  filmChat: () => ({ session: session(FOUR, SPRITE), chat: chat(THREAD) }),
  filmPeople: () => ({ session: session(CROWD, SPRITE), chat: chat(THREAD) }),
};

const made = new Map<string, RoomViews>();
export function roomState(name: string): RoomViews {
  const known = made.get(name);
  if (known) return known;
  const views: RoomViews = { session: null, chat: chat([]), affinity: null, around: null, ...(STATES[name] ?? STATES.hall!)() };
  made.set(name, views);
  return views;
}
