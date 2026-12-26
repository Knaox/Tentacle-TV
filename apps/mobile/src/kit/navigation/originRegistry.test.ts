import { describe, expect, it } from "vitest";
import { OriginRegistry, TOUCH_MEMORY_MS, type OriginHandle } from "./originRegistry";
import type { Rect, Stage } from "./zoomGeometry";

const stage: Stage = { width: 393, height: 852, corner: 50 };
const rect = (y = 300, x = 20): Rect => ({ x, y, w: 118, h: 177 });

function mount(registry: OriginRegistry, id: string | null, place: Rect | null = rect(), scope = "home") {
  const handle: OriginHandle = { uid: registry.claimUid(), id, scope, image: null, radius: 12, measure: () => place, setHidden: () => {} };
  return { handle, unmount: registry.add(handle) };
}

describe("d'où part l'image", () => {
  it("de la carte touchée, même si une autre rangée montre le même titre", () => {
    const r = new OriginRegistry();
    mount(r, "media:1");
    const second = mount(r, "media:1", rect(600));
    r.touch(second.handle.uid, 0);
    expect(r.departure("media:1", "home", stage, 100)?.origin.uid).toBe(second.handle.uid);
  });
  it("d'une carte à l'écran quand l'ouverture vient d'ailleurs (une feuille), même longtemps après", () => {
    const r = new OriginRegistry();
    const card = mount(r, "media:1");
    expect(r.departure("media:1", "home", stage, 99_999)?.origin.uid).toBe(card.handle.uid);
  });
  it("jamais de l'image d'un AUTRE titre", () => {
    const r = new OriginRegistry();
    const other = mount(r, "media:2");
    r.touch(other.handle.uid, 0);
    expect(r.departure("media:1", "home", stage, 10)).toBeNull();
  });
  it("d'une image sans nom, seulement si le doigt vient de s'y poser", () => {
    const r = new OriginRegistry();
    const hero = mount(r, null);
    r.touch(hero.handle.uid, 0);
    expect(r.departure("media:1", "home", stage, 200)?.origin.uid).toBe(hero.handle.uid);
    expect(r.departure("media:1", "home", stage, TOUCH_MEMORY_MS + 1)).toBeNull();
  });
  it("ni d'un onglet caché, ni d'une carte sortie de l'écran", () => {
    const r = new OriginRegistry();
    mount(r, "media:1", rect(), "library");
    mount(r, "media:3", rect(-400));
    expect(r.departure("media:1", "home", stage, 0)).toBeNull();
    expect(r.departure("media:3", "home", stage, 0)).toBeNull();
  });
});

describe("où elle revient", () => {
  it("dans SA carte, là où elle est maintenant", () => {
    const r = new OriginRegistry();
    let place = rect();
    const handle: OriginHandle = { uid: r.claimUid(), id: "media:1", scope: "home", image: null, radius: 12, measure: () => place, setHidden: () => {} };
    r.add(handle);
    place = rect(420, 150);
    expect(r.arrival(handle, "home", "media:1", stage)?.rect).toEqual(place);
  });
  it("sa carte démontée (rangée rechargée), dans celle qui l'a remplacée", () => {
    const r = new OriginRegistry();
    const old = mount(r, "media:1");
    old.unmount();
    const fresh = mount(r, "media:1", rect(200));
    expect(r.arrival(old.handle, "home", "media:1", stage)?.origin.uid).toBe(fresh.handle.uid);
  });
  it("nulle part si aucune carte ne le montre plus : la page redescend", () => {
    const r = new OriginRegistry();
    const old = mount(r, "media:1");
    old.unmount();
    expect(r.arrival(old.handle, "home", "media:1", stage)).toBeNull();
  });
});
