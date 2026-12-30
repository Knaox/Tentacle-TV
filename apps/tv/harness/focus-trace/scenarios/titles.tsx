import { useLayoutEffect, useMemo } from "react";
import { createFocusStore } from "@bench/focusStore";
import { usePage, type PageUnderTest } from "@bench/titlePage";
import { advance, mount, screenFocused, step } from "../runtime";

/**
 * Le focus suit le TITRE, sur les vrais crochets d'une page en rangées (le
 * magasin, le retour, la bande, le suivi) et un moteur de focus factice :
 * - une vue est à un titre (`key` de React) : la liste réordonnée, elle change de
 *   clé et GARDE le focus, sans aucun événement — comme UIKit ;
 * - `hasTVPreferredFocus: true` lui donne le focus, un instant après ;
 * - l'écran couvert le perd, et le rend au retour à la vue qui l'avait.
 *
 * Chaque essai finit sur la même question : le titre qu'un OK lirait.
 */

type Store = ReturnType<typeof createFocusStore>;
type Titles = readonly { id: string; group?: string }[];

const RETURN_MS = 60;
const FOCUS_MS = 16;

function world(row: string, first: Titles, start: string) {
  const store: Store = createFocusStore();
  const bindings = new Map<string, NonNullable<ReturnType<Store["binder"]>>>();
  const nodes = new Map<string, unknown>();
  let focused: string | null = null;
  let page: PageUnderTest | null = null;
  let titles = first;

  const move = (id: string | null) => {
    if (id === focused || (id !== null && !bindings.has(id))) return;
    const before = focused;
    focused = id;
    step(() => {
      if (before) bindings.get(before)?.onBlur?.();
      if (id) bindings.get(id)?.onFocus?.();
    });
  };
  const nodeOf = (id: string) => {
    if (!nodes.has(id)) {
      nodes.set(id, {
        __handle: nodes.size + 1,
        setNativeProps: (props: Record<string, unknown>) => {
          if (props.hasTVPreferredFocus === true) setTimeout(() => move(id), FOCUS_MS);
        },
      });
    }
    return nodes.get(id);
  };
  function View({ id, focusKey }: { id: string; focusKey: string }) {
    const binding = store.binder(focusKey, "card")!;
    useLayoutEffect(() => {
      bindings.set(id, binding);
      (binding.ref as (node: unknown) => void)?.(nodeOf(id));
      return () => (binding.ref as (node: unknown) => void)?.(null);
    }, [id, binding]);
    useLayoutEffect(() => () => {
      bindings.delete(id);
      if (focused === id) focused = null;
    }, [id]);
    return null;
  }
  function Page({ list }: { list: Titles }) {
    const rows = useMemo(() => new Map([[row, list]]), [list]);
    page = usePage(store, rows, row);
    return (
      <>
        <View id="nav" focusKey="nav:Home" />
        {list.map(({ id }, index) => <View key={id} id={id} focusKey={row === "hero" && index === 0 ? "hero:primary" : `${row}:${index}`} />)}
      </>
    );
  }

  screenFocused(true);
  const view = mount(<Page list={titles} />);
  advance(800);
  move(start);
  advance(400);
  const at = (key: string | null) => {
    const index = key === "hero:primary" ? 0 : Number(/:(\d+)$/.exec(key ?? "")?.[1] ?? -1);
    return titles[index]?.id ?? null;
  };
  return {
    /** L'écran est couvert (le lecteur) : il perd le focus, le moteur retient la vue. */
    cover() {
      const held = focused;
      move(null);
      screenFocused(false);
      return () => {
        screenFocused(true);
        setTimeout(() => { if (focused === null && held && bindings.has(held)) move(held); }, RETURN_MS);
      };
    },
    list(next: Titles) {
      titles = next;
      view.render(<Page list={next} />);
    },
    /** Une vue DÉPLACÉE dans la hiérarchie perd le focus : le moteur en choisit une à côté. */
    lose(to: string) {
      setTimeout(() => move(to), FOCUS_MS);
    },
    rail: () => move("nav"),
    /** DROITE depuis le rail : la clé de contenu de la page. */
    leaveRail() {
      const key = page!.contentKey();
      move(at(key));
    },
    move,
    end: () => ({ focus: focused, scene: page!.scene() === null ? null : titles[page!.scene()!]?.id ?? null, content: at(page!.contentKey()) }),
    close: () => view.unmount(),
  };
}

const films = (...ids: string[]): Titles => ids.map((id) => ({ id }));
const hoist = (list: Titles, id: string): Titles => [...list.filter((t) => t.id === id), ...list.filter((t) => t.id !== id)];
const STRIP = films("orgueil", "chevaliers", "irreversible", "flight", "lovely", "temps", "short", "never");

export type Failure = { essai: string; attendu: string; obtenu: unknown };

export function titles(): { played: number; failures: Failure[] } {
  const failures: Failure[] = [];
  let played = 0;
  const expect = (essai: string, attendu: string, obtenu: ReturnType<ReturnType<typeof world>["end"]>, scene = true) => {
    played += 1;
    if (obtenu.focus !== attendu || obtenu.content !== attendu || (scene && obtenu.scene !== attendu)) failures.push({ essai, attendu, obtenu });
  };

  // La liste se réordonne avant le retour, pendant qu'il se joue, ou bien après.
  for (const id of ["chevaliers", "lovely", "never"]) {
    for (const delay of [-300, -1, 0, 20, 45, 60, 80, 95, 110, 130, 160, 220, 300, 700, 2_000]) {
      const w = world("hero", STRIP, id);
      const back = w.cover();
      advance(5_000);
      if (delay < 0) w.list(hoist(STRIP, id));
      if (delay < 0) advance(-delay);
      back();
      if (delay >= 0) {
        advance(delay);
        w.list(hoist(STRIP, id));
      }
      advance(1_200);
      expect(`« ${id} », liste réordonnée à ${delay} ms du retour`, id, w.end());
      w.rail();
      advance(300);
      w.leaveRail();
      advance(300);
      expect(`… puis la barre et DROITE`, id, w.end());
      w.close();
    }
  }

  // Un film terminé quitte la bande : celui qui prend sa place, et la page le sait.
  for (const delay of [-1, 30, 90, 400]) {
    const w = world("hero", STRIP, "chevaliers");
    const back = w.cover();
    advance(1_000);
    const left = STRIP.filter((t) => t.id !== "chevaliers");
    if (delay < 0) w.list(left);
    back();
    if (delay >= 0) {
      advance(delay);
      w.list(left);
    }
    advance(1_200);
    expect(`film terminé, liste relue à ${delay} ms`, "irreversible", w.end());
    w.close();
  }

  // La liste change sous le focus et sa vue est déplacée : le focus tombe à côté, il est rendu au titre.
  {
    const w = world("hero", STRIP, "orgueil");
    w.list(hoist(STRIP, "never"));
    w.lose("never");
    advance(1_200);
    expect("un autre titre passe devant, sous le focus", "orgueil", w.end());
    w.close();
  }

  // L'utilisateur, lui, va où il veut, y compris juste après.
  {
    const w = world("hero", STRIP, "chevaliers");
    w.list(hoist(STRIP, "chevaliers"));
    advance(400);
    w.move("orgueil");
    advance(600);
    expect("un pas de l'utilisateur après le changement", "orgueil", w.end());
    w.close();
  }

  // Les autres rangées dont l'ordre change pendant qu'on regarde.
  const watched = films("a", "b", "c", "d");
  const nextUp: Titles = [{ id: "k1", group: "kassos" }, { id: "g3", group: "gto" }, { id: "s8", group: "spy" }];
  for (const delay of [-1, 20, 60, 95, 300, 900]) {
    for (const [row, before, from, after, to] of [
      ["watched", watched, "d", hoist(watched, "d"), "d"],
      ["nextUp", nextUp, "s8", [{ id: "s9", group: "spy" }, nextUp[0], nextUp[1]], "s9"],
    ] as const) {
      const w = world(row, before, from);
      const back = w.cover();
      advance(1_000);
      if (delay < 0) w.list(after);
      back();
      if (delay >= 0) {
        advance(delay);
        w.list(after);
      }
      advance(1_200);
      expect(`${row}, liste relue à ${delay} ms`, to, w.end(), false);
      w.close();
    }
  }
  return { played, failures };
}
