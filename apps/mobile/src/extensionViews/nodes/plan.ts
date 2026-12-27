/**
 * LE PLAN d'une vue sur un écran étroit : quels nœuds se suivent en une seule rangée d'outils, ce qui ouvre la page (sa
 * scène, sa barre d'onglets, sa recherche), ce qui monte dans un titre. Aucune règle d'extension : de la mise en page. Pur.
 */
import type { NodeOf, ViewAction, ViewField, ViewNode } from "../types";

export type Tool = NodeOf<"tabs"> | NodeOf<"filters">;
/** `at` : la place du premier nœud dans la vue ; elle survit aux relectures. */
export type Block = { kind: "node"; node: ViewNode; at: string } | { kind: "tools"; tools: Tool[]; at: string };

const isTool = (node: ViewNode): node is Tool => (node.kind === "tabs" && !node.sticky) || node.kind === "filters";

export function planNodes(nodes: readonly ViewNode[], at: string): Block[] {
  const blocks: Block[] = [];
  nodes.forEach((node, rank) => {
    const last = blocks[blocks.length - 1];
    if (!isTool(node)) blocks.push({ kind: "node", node, at: `${at}.${rank}` });
    else if (last?.kind === "tools") last.tools.push(node);
    else blocks.push({ kind: "tools", tools: [node], at: `${at}.${rank}` });
  });
  return blocks;
}

export type SearchFieldOf = ViewField & { kind: "search" };
/** Un bloc de filtres qui n'est qu'une recherche. */
export function searchOf(node: ViewNode): SearchFieldOf | null {
  if (node.kind !== "filters" || !node.live) return null;
  const fields = node.sections.flatMap((section) => section.fields);
  return fields.length === 1 && fields[0].kind === "search" ? (fields[0] as SearchFieldOf) : null;
}

/** Une puce : une section de filtres, ou un choix ramené à sa valeur. */
export interface FilterChipSpec {
  key: string;
  title: string;
  /** Ce qui est posé, dans les mots de la vue ; rien : la puce dit son nom. */
  summary: string | null;
  posed: boolean;
  fields: ViewField[];
  live: boolean;
  count: number | null;
}

export interface ToolPlan {
  /** Le choix montré en entier. */
  main: NodeOf<"tabs"> | null;
  /** Les autres choix : une puce chacun, qui s'ouvre. */
  folded: NodeOf<"tabs">[];
  pills: NodeOf<"tabs">[];
  search: SearchFieldOf | null;
  chips: FilterChipSpec[];
}

/**
 * Une suite d'outils tient en trois lignes au plus : un choix en entier, une ligne de puces, les états. Quand plusieurs choix
 * se suivent, celui que la vue pousse au bout (la façon de voir) reste entier, les autres se replient.
 */
export function planTools(tools: readonly Tool[]): ToolPlan {
  const plan: ToolPlan = { main: null, folded: [], pills: [], search: null, chips: [] };
  const choices: NodeOf<"tabs">[] = [];
  for (const tool of tools) {
    if (tool.kind === "tabs") (tool.style === "pills" ? plan.pills : choices).push(tool);
    else {
      const search = searchOf(tool);
      if (search && !plan.search) plan.search = search;
      // Une clé déjà offerte par cette rangée ne l'est pas deux fois (un tri en tête, le même dans les filtres).
      else plan.chips.push(...chipsOf(tool).filter(({ fields }) => !fields.every(({ key }) => plan.chips.some((chip) => chip.fields.some((field) => field.key === key)))));
    }
  }
  const main = choices.length === 1 ? choices[0] : choices.find(({ align }) => align === "end") ?? null;
  plan.main = main;
  plan.folded = choices.filter((one) => one !== main);
  return plan;
}

function chipsOf({ sections, live, resultCount }: NodeOf<"filters">): FilterChipSpec[] {
  return sections.flatMap((section): FilterChipSpec[] => {
    const base = { live, count: resultCount };
    if (section.title) return [{ ...base, key: section.fields.map(({ key }) => key).join("+"), title: section.title, summary: section.summary, posed: section.posed === true, fields: section.fields }];
    return section.fields.map((field) => ({ ...base, key: field.key, title: field.label, summary: shownOf(field), posed: section.posed === true, fields: [field] }));
  });
}

/** Un choix sans résumé se dit par le libellé de sa valeur. */
const shownOf = (field: ViewField): string | null => (field.kind === "select" ? field.options.find(({ value }) => value === field.value)?.label ?? null : null);

export interface PagePlan {
  /** La barre d'onglets accrochée, et la recherche posée juste avant elle. */
  tabs: NodeOf<"tabs"> | null;
  search: SearchFieldOf | null;
  /** Ce qui ouvre la page sur une image. */
  scene: { node: NodeOf<"carousel"> | NodeOf<"header">; at: string } | null;
  blocks: Block[];
}

/** `leads` : la vue est une fiche ouverte pour elle-même ; son en-tête est toujours une scène, surtitre compris. */
export function planPage(body: readonly ViewNode[], leads = false): PagePlan {
  const sticky = body.findIndex((node) => node.kind === "tabs" && node.sticky);
  const search = sticky > 0 ? searchOf(body[sticky - 1]) : null;
  const skipped = new Set([sticky, search ? sticky - 1 : -1]);
  const rest = body.map((node, rank) => ({ node, rank })).filter(({ rank }) => !skipped.has(rank));
  const first = rest[0];
  const opens = first && (first.node.kind === "carousel" || (first.node.kind === "header" && (leads ? hasPicture(first.node) : first.node.backdrop !== null && first.node.eyebrow === null)));
  const scene = opens ? { node: first.node as NodeOf<"carousel"> | NodeOf<"header">, at: `n.${first.rank}` } : null;
  const shown = scene ? rest.slice(1) : rest;
  // Les places gardent le rang du nœud dans la vue : un onglet ou une scène de plus ne déplace aucun repli.
  const blocks: Block[] = [];
  let run: { tools: Tool[]; from: number } | null = null;
  for (const { node, rank } of shown) {
    if (isTool(node) && run && rank === run.from + run.tools.length) { run.tools.push(node); continue; }
    if (isTool(node)) { run = { tools: [node], from: rank }; blocks.push({ kind: "tools", tools: run.tools, at: `n.${rank}` }); continue; }
    run = null;
    blocks.push({ kind: "node", node, at: `n.${rank}` });
  }
  const tabs = sticky < 0 ? null : (body[sticky] as NodeOf<"tabs">);
  return { tabs, search, scene, blocks };
}

const hasPicture = (node: NodeOf<"header">) => node.backdrop !== null || node.image !== null;

/** Le « Tout voir » d'une section : le sien, sinon celui de la collection qu'elle porte seule. */
export function seeAllOf({ actions, children }: Pick<NodeOf<"section">, "actions" | "children">): { action: ViewAction; at: number } | null {
  const own = actions.findIndex(({ tone }) => tone !== "primary" && tone !== "danger");
  if (own >= 0 && actions.length === 1) return { action: actions[own], at: own };
  const [only] = children;
  if (actions.length === 0 && children.length === 1 && only.kind === "grid" && only.seeAll) return { action: only.seeAll, at: -1 };
  return null;
}

/** L'image dont une page sans scène prend les couleurs : ce qui arrive en premier, la prochaine sortie. */
export function featuredPicture(body: readonly ViewNode[]): string | null {
  for (const node of body) {
    if (node.kind === "section" || node.kind === "columns") {
      const found = featuredPicture(node.children);
      if (found) return found;
    } else if (node.kind === "list" && node.look === "wall") {
      const found = node.items.find(({ image }) => image)?.image?.url;
      if (found) return found;
    } else if (node.kind === "calendar") {
      const coming = node.events.find(({ date, image }) => image && (!node.today || date >= node.today)) ?? [...node.events].reverse().find(({ image }) => image);
      if (coming?.image) return coming.image.url;
    }
  }
  return null;
}
