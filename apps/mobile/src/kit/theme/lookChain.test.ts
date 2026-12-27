import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { LookColors } from "./fromLook";
import { HOLD_MS, followLooks, lookKey, type LookReply, type LookSource } from "./lookChain";

const look = (name: string, wants: string[] = []) => ({ wants, dark: { surface0: name } as LookColors, light: { surface0: name } as LookColors }) as LookReply;
const shown = (show: ReturnType<typeof vi.fn>) => show.mock.calls.map(([looks]) => looks[0].dark.surface0);

/** Un moteur d'essai : il connaît une image une fois ses pixels reçus. `slow` : le temps de lire une image. */
function engine(slow = 10, readable = (_url: string) => true) {
  const known = new Map<string, string>();
  const source: LookSource = {
    looks: vi.fn(async (asks) => asks.map(({ pictures = [] }) => {
      for (const url of pictures) {
        if (!known.has(url)) return look("thème", [url]);
        if (known.get(url)) return look(url);
      }
      return look("thème");
    })),
    learn: vi.fn(async (url, pixels) => { known.set(url, pixels); }),
    readPixels: vi.fn((url) => new Promise<string>((done) => { setTimeout(() => done(readable(url) ? "px" : ""), slow); })),
  };
  return source;
}

describe("des images aux couleurs", () => {
  beforeEach(() => { vi.useFakeTimers(); });
  afterEach(() => { vi.useRealTimers(); });

  it("une image déjà connue : ses couleurs, une seule fois", async () => {
    const source = engine();
    await source.learn("fond", "px");
    const show = vi.fn();
    followLooks(source, [{ pictures: ["fond"] }], show);
    await vi.runAllTimersAsync();
    expect(shown(show)).toEqual(["fond"]);
    expect(source.readPixels).not.toHaveBeenCalled();
  });

  it("une image neuve lue à temps : jamais le thème entre deux films", async () => {
    const show = vi.fn();
    followLooks(engine(HOLD_MS - 50), [{ pictures: ["fond"] }], show);
    await vi.runAllTimersAsync();
    expect(shown(show)).toEqual(["fond"]);
  });

  it("une image qui traîne : ce qu'on a à 450 ms, puis la bonne", async () => {
    const show = vi.fn();
    followLooks(engine(2000), [{ pictures: ["fond"] }], show);
    await vi.advanceTimersByTimeAsync(HOLD_MS - 1);
    expect(show).not.toHaveBeenCalled();
    await vi.runAllTimersAsync();
    expect(shown(show)).toEqual(["thème", "fond"]);
  });

  it("un fond illisible laisse sa place à l'affiche ; aucune image lisible, et c'est le thème", async () => {
    const [first, second] = [vi.fn(), vi.fn()];
    followLooks(engine(5, (url) => url !== "fond"), [{ pictures: ["fond", "affiche"] }], first);
    followLooks(engine(5, () => false), [{ pictures: ["fond", "affiche"] }], second);
    await vi.runAllTimersAsync();
    expect(shown(first)).toEqual(["affiche"]);
    expect(shown(second)).toEqual(["thème"]);
  });

  it("plusieurs titres d'un coup : une image commune ne se lit qu'une fois", async () => {
    const source = engine();
    const show = vi.fn();
    followLooks(source, [{ pictures: ["a"] }, { pictures: ["b"] }, { pictures: ["a"] }], show);
    await vi.runAllTimersAsync();
    expect(source.readPixels).toHaveBeenCalledTimes(2);
    expect(show.mock.calls.at(-1)![0].map((one: LookReply) => one.dark.surface0)).toEqual(["a", "b", "a"]);
  });

  it("l'écran passe à un autre titre : plus rien ne se montre", async () => {
    const show = vi.fn();
    const stop = followLooks(engine(2000), [{ pictures: ["fond"] }], show);
    await vi.advanceTimersByTimeAsync(100);
    stop();
    await vi.runAllTimersAsync();
    expect(show).not.toHaveBeenCalled();
  });

  it("un moteur qui refuse ou qui tombe : les couleurs ne bougent pas", async () => {
    const show = vi.fn();
    followLooks({ ...engine(), looks: async () => null }, [{}], show);
    followLooks({ ...engine(), looks: async () => { throw new Error("porte fermée"); } }, [{}], show);
    await vi.runAllTimersAsync();
    expect(show).not.toHaveBeenCalled();
  });
});

describe("le nom sous lequel les couleurs se retiennent", () => {
  const backdrop = "http://a:1/Items/f1/Images/Backdrop";
  const poster = "http://a:1/Items/f1/Images/Primary?maxHeight=480&tag=p";

  it("sépare l'affiche rouge du décor bleu d'un même film", () => {
    expect(lookKey({ id: "f1", pictures: [poster] })).not.toBe(lookKey({ id: "f1", pictures: [backdrop, poster] }));
  });

  it("reconnaît le même décor à une autre taille, par une autre adresse", () => {
    const small = lookKey({ id: "f1", pictures: [`${backdrop}?maxWidth=128`] });
    expect(small).toBe(lookKey({ id: "f1", pictures: ["https://b/api/jellyfin/Items/f1/Images/Backdrop?maxWidth=1920&tag=x", poster] }));
    expect(small).not.toBe(lookKey({ id: "f1", place: "own", pictures: [backdrop] }));
  });

  it("marche sans image", () => {
    expect(lookKey({ id: "" })).toBe("page::");
  });
});
