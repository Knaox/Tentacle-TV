import { readdirSync, statSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it, vi } from "vitest";
import { AVATAR_CHARACTERS } from "@tentacle-tv/shared";
import { drawGuestCharacter, shuffledTroupe } from "./guestCharacter";

const IDS = AVATAR_CHARACTERS.map((character) => character.id);

/** Un hasard rejouable. */
function dice(...rolls: number[]) {
  let at = 0;
  return () => rolls[at++ % rolls.length] ?? 0;
}

describe("la pioche", () => {
  it("bat toute la troupe : chacun une fois, dans un autre ordre", () => {
    const deck = shuffledTroupe(dice(0.1, 0.7, 0.3, 0.9, 0.5));
    expect([...deck].sort()).toEqual([...IDS].sort());
    expect(deck).not.toEqual(IDS);
    expect(shuffledTroupe(dice(0.8, 0.2, 0.6))).not.toEqual(deck);
  });

  it("chaque personnage peut sortir le premier", () => {
    // Un hasard rejouable (congruentiel) : mille tirages de suite.
    let seed = 7;
    const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
    expect(new Set(Array.from({ length: 1000 }, () => shuffledTroupe(random)[0])).size).toBe(IDS.length);
  });

  it("un hasard qui rendrait 1 ne sort pas du paquet", () => {
    expect(shuffledTroupe(() => 1)).toEqual(IDS);
  });
});

describe("celui qu'on propose", () => {
  const WEIGHTS: Record<string, number> = { huit: 100, bulle: 200, plaid: 300 };
  const weigh = (id: string) => Promise.resolve(WEIGHTS[id] ?? null);

  it("passe ceux que la famille porte déjà", async () => {
    await expect(drawGuestCharacter(["huit", "bulle", "plaid"], new Set([100, 200, 9999]), weigh)).resolves.toBe("plaid");
  });

  it("sans photo dans la famille, le premier, et rien ne se pèse", async () => {
    const scale = vi.fn(weigh);
    await expect(drawGuestCharacter(["bulle", "huit"], new Set(), scale)).resolves.toBe("bulle");
    expect(scale).not.toHaveBeenCalled();
  });

  it("un poids inconnu n'exclut rien ; tous portés, le premier quand même", async () => {
    await expect(drawGuestCharacter(["inconnu", "huit"], new Set([100]), weigh)).resolves.toBe("inconnu");
    await expect(drawGuestCharacter(["huit", "bulle"], new Set([100, 200]), weigh)).resolves.toBe("huit");
    await expect(drawGuestCharacter([], new Set([100]), weigh)).resolves.toBeNull();
  });

  it("chaque image de la troupe a son poids à elle : c'est ce qui la reconnaît", () => {
    const dir = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../apps/web/public/avatars");
    const weights = readdirSync(dir).filter((name) => name.endsWith(".webp")).map((name) => statSync(resolve(dir, name)).size);
    expect(weights).toHaveLength(IDS.length);
    expect(new Set(weights).size).toBe(weights.length);
  });
});
