import { describe, expect, it } from "vitest";
import type { NodeOf, ViewAction, ViewField, ViewNode } from "../types";
import { featuredPicture, planNodes, planPage, planTools, searchOf, seeAllOf, type Tool } from "./plan";

const field = (kind: ViewField["kind"], key = "q", extra: Partial<ViewField> = {}): ViewField => ({
  key, kind, label: key, hint: null, placeholder: null, required: false, value: null, secretSet: false, options: [], min: null, max: null, step: null, debounceMs: null, change: null, ...extra,
});
const filters = (fields: ViewField[], extra: Partial<NodeOf<"filters">> = {}, title: string | null = null): NodeOf<"filters"> => ({
  kind: "filters", sections: [{ title, summary: null, collapsed: false, fields }], resultCount: null, live: true, align: "start", ...extra,
});
const tabs = (param: string, extra: Partial<NodeOf<"tabs">> = {}): NodeOf<"tabs"> => ({
  kind: "tabs", param, style: "segmented", selected: "a", sticky: false, align: "start", tabs: [{ value: "a", label: "A", badge: null, icon: null }, { value: "b", label: "B", badge: null, icon: null }], ...extra,
});
const text: ViewNode = { kind: "text", text: "Bonjour", style: "body", tone: "neutral", clamp: null };
const image = (url: string) => ({ url, auth: false, alt: null });
const header = (extra: Partial<NodeOf<"header">> = {}): NodeOf<"header"> => ({
  kind: "header", eyebrow: null, title: "Pain", subtitle: null, image: null, backdrop: null, meta: [], text: null, badges: [], logos: [], subject: null, open: null, actions: [], ...extra,
});
const action = (id: string, tone: ViewAction["tone"]): ViewAction => ({ id, label: id, icon: null, tone, confirm: null, disabled: false, pressed: null, do: { kind: "refresh" } });

describe("le plan d'une page d'extension", () => {
  it("met la barre accrochée et la recherche qui la précède dans l'en-tête, une image en tête dans la scène", () => {
    const plan = planPage([filters([field("search")]), tabs("tab", { sticky: true, style: "tabs" }), { kind: "carousel", slides: [] }, text]);
    expect(plan.tabs?.param).toBe("tab");
    expect(plan.search?.key).toBe("q");
    expect(plan.scene?.node.kind).toBe("carousel");
    // Le texte garde sa place dans la vue : ce qu'on y a déplié survit à une relecture.
    expect(plan.blocks.map(({ at }) => at)).toEqual(["n.3"]);
  });

  it("n'ouvre sur un en-tête que s'il a un fond et pas de surtitre ; une fiche, dès qu'elle a une image", () => {
    const best = header({ eyebrow: "Meilleur résultat", backdrop: image("a") });
    expect(planPage([best]).scene).toBeNull();
    expect(planPage([header({ backdrop: image("a") })]).scene).not.toBeNull();
    expect(planPage([header({ eyebrow: "Plat", image: image("a") })], true).scene).not.toBeNull();
    expect(planPage([header({ eyebrow: "Plat" })], true).scene).toBeNull();
  });

  it("réunit les outils qui se suivent, et rien d'autre", () => {
    const blocks = planNodes([tabs("a"), filters([field("search")]), text, tabs("b")], "n");
    expect(blocks.map((block) => (block.kind === "tools" ? block.tools.length : block.node.kind))).toEqual([2, "text", 1]);
    expect(blocks.map(({ at }) => at)).toEqual(["n.0", "n.2", "n.3"]);
  });
});

describe("une rangée d'outils", () => {
  const plan = (...tools: Tool[]) => planTools(tools);
  it("montre un choix seul en entier ; à plusieurs, celui poussé au bout, les autres repliés", () => {
    expect(plan(tabs("type")).main?.param).toBe("type");
    const both = plan(tabs("scope"), tabs("layout", { align: "end" }));
    expect([both.main?.param, both.folded.map(({ param }) => param)]).toEqual(["layout", ["scope"]]);
    const two = plan(tabs("scope"), tabs("type"), tabs("state", { style: "pills" }));
    expect([two.main, two.folded.length, two.pills.length]).toEqual([null, 2, 1]);
  });

  it("fait une puce par section titrée, et par champ sans titre ; une recherche seule n'en est pas une", () => {
    const sort = field("select", "sort", { value: "new", options: [{ value: "new", label: "Récents", hint: null, image: null, disabled: false }] });
    const both = plan(filters([sort]), filters([field("range", "years"), field("toggle", "veg")], {}, "Plus"), filters([field("search")]));
    expect(both.chips.map(({ key, title, summary }) => [key, title, summary])).toEqual([["sort", "sort", "Récents"], ["years+veg", "Plus", null]]);
    expect(both.search?.key).toBe("q");
    expect(searchOf(filters([field("search")], { live: false }))).toBeNull();
  });

  it("n'offre pas deux fois le même champ quand deux filtres le portent", () => {
    const sort = field("select", "sort");
    expect(plan(filters([sort]), filters([sort, field("toggle", "veg")])).chips.map(({ key }) => key)).toEqual(["sort", "veg"]);
  });
});

describe("une section", () => {
  const grid: NodeOf<"grid"> = { kind: "grid", layout: "poster", row: true, total: null, items: [], empty: null, more: null, select: null, seeAll: action("all", "quiet") };
  it("monte le « Tout voir » de la collection qu'elle porte seule ; un geste mis en avant reste un bouton", () => {
    expect(seeAllOf({ actions: [], children: [grid] })?.action.id).toBe("all");
    expect(seeAllOf({ actions: [action("more", "secondary")], children: [text] })?.action.id).toBe("more");
    expect(seeAllOf({ actions: [action("ask", "primary")], children: [grid] })).toBeNull();
  });
});

describe("l'image dont la page prend les couleurs", () => {
  const event = (date: string, url: string | null): NodeOf<"calendar">["events"][number] => ({ id: date, date, time: null, title: "", subtitle: null, image: url ? image(url) : null, tone: "neutral", badges: [], logos: [], subject: null, open: null });
  const calendar = (events: NodeOf<"calendar">["events"]): ViewNode => ({ kind: "calendar", mode: "week", param: "at", value: "2026-12-21", title: "", prev: null, next: null, today: "2026-12-24", events });
  it("est la prochaine sortie, sinon la dernière", () => {
    expect(featuredPicture([calendar([event("2026-12-22", "hier"), event("2026-12-26", "demain")])])).toBe("demain");
    expect(featuredPicture([calendar([event("2026-12-21", "a"), event("2026-12-22", "b")])])).toBe("b");
    expect(featuredPicture([text])).toBeNull();
  });
});
