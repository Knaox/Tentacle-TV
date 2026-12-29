/**
 * Octave (mobile) — LES PAGES GARDÉES SUR L'APPAREIL, rendues au cache de l'app à l'ouverture d'Octave (`freshness/pages`) : chacune
 * se montre aussitôt, puis se rafraîchit derrière. C'est le MOTEUR qui les garde, les range par compte, tient leurs bornes et
 * les sert hors ligne (`core/…/freshness/pages.rs`) ; ici, on ne fait que les poser sous leur nom.
 */
import type { InfiniteData, QueryClient, QueryKey } from "@tanstack/react-query";
import { askCore, coreKey, corePagesKey, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { FreshnessKept } from "@tentacle-tv/core/generated/FreshnessKept";
import { APP_BUILD, APP_VERSION } from "../../../me/appVersion";
import { whenCoreLaunched } from "../../../core/coreLaunch";
import { adoptFormerPages } from "./formerPages";
import { formerKeyOf } from "./formerKeys";

/** Une question du moteur, telle qu'elle a été posée. */
export type AskedIntent = { domain: string; type: string; call?: string; cursor?: string | null } & Record<string, unknown>;

/** Ce build de l'app : une vue composée par un autre n'a peut-être pas la même forme, le moteur ne la rend pas. */
const BUILD = `${APP_VERSION} (${APP_BUILD ?? ""})`;

interface KeptPage {
  intent: AskedIntent;
  data: unknown;
  at: number;
}

interface Opening {
  owner: string;
  done: Promise<KeptPage[]>;
  /** Lues, pas encore posées. */
  read: KeptPage[] | null;
}

let opening: Opening | null = null;

async function readKept(): Promise<KeptPage[]> {
  await whenCoreLaunched();
  const door = await whenCoreDoorSettled();
  if (!door) return [];
  await adoptFormerPages(door);
  const kept = await askCore(door, { domain: "freshness", type: "pages", build: BUILD });
  return kept.ok ? kept.data.map(({ intent, data, savedAtMs }: FreshnessKept) => ({ intent: intent as AskedIntent, data, at: savedAtMs })) : [];
}

/** Lance la lecture, une fois par compte : au lancement dans Octave, avant même que sa coquille se monte. */
export function openKeptPages(owner: string): Promise<KeptPage[]> {
  if (opening?.owner === owner) return opening.done;
  const mine: Opening = { owner, done: readKept().catch(() => []), read: null };
  void mine.done.then((pages) => { mine.read = pages; });
  opening = mine;
  return mine.done;
}

/** La page d'un curseur : la même question, plus loin dans la liste. */
const placeOf = ({ intent }: KeptPage): string => JSON.stringify(coreKey({ ...intent, cursor: undefined } as AskedIntent)[1], Object.keys(intent).sort());

const nextOf = (page: KeptPage): string | null | undefined => (page.data as { cursor?: string | null } | null)?.cursor;

/** Une liste lue page par page, remise bout à bout ; `null` : cette question n'est pas la première page d'une liste. */
export function listOf(first: KeptPage, all: ReadonlyMap<string, KeptPage>): InfiniteData<unknown, string | null> | null {
  if (nextOf(first) === undefined || first.intent.cursor) return null;
  const list: InfiniteData<unknown, string | null> = { pages: [first.data], pageParams: [null] };
  let cursor = nextOf(first);
  while (cursor && !list.pageParams.includes(cursor)) {
    const page = all.get(`${placeOf(first)} ${cursor}`);
    if (!page) break;
    list.pages.push(page.data);
    list.pageParams.push(cursor);
    cursor = nextOf(page);
  }
  return list;
}

/** Pose les pages lues ; une réponse arrivée entre-temps est plus neuve. `false` : elles ne sont pas encore là. */
export function showKeptPages(client: QueryClient, owner: string): boolean {
  const pages = opening?.owner === owner ? opening.read : null;
  if (pages === null) return false;
  const all = new Map(pages.map((page) => [`${placeOf(page)} ${page.intent.cursor ?? ""}`, page]));
  const pose = (key: QueryKey | null, data: unknown, at: number): void => {
    if (key && client.getQueryData(key) === undefined) client.setQueryData(key, data, { updatedAt: at });
  };
  for (const page of pages) {
    const list = listOf(page, all);
    pose(coreKey(page.intent), page.data, page.at);
    if (list) pose(corePagesKey(page.intent), list, page.at);
    if (!page.intent.cursor) pose(formerKeyOf(page.intent, page.data), list ?? page.data, page.at);
  }
  if (opening) opening.read = [];
  return true;
}
