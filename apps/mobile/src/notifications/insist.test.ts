import { describe, expect, it, vi } from "vitest";
import { insist } from "./insist";

const wait = async () => undefined;

describe("un ordre parti avant la séance", () => {
  it("repart jusqu'à ce que le moteur l'accepte, et pas une fois de plus", async () => {
    const answers = [{ ok: false }, { ok: false }, { ok: true }];
    const ask = vi.fn(async () => answers.shift()!);
    expect(await insist(ask, wait)).toEqual({ ok: true });
    expect(ask).toHaveBeenCalledTimes(3);
  });

  it("accepté du premier coup : un seul envoi ; toujours refusé : il renonce", async () => {
    const yes = vi.fn(async () => ({ ok: true }));
    await insist(yes, wait);
    expect(yes).toHaveBeenCalledOnce();
    const no = vi.fn(async () => ({ ok: false }));
    expect(await insist(no, wait)).toEqual({ ok: false });
    expect(no).toHaveBeenCalledTimes(4);
  });
});
