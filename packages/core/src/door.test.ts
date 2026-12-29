import { describe, expect, it, vi } from "vitest";
import { ask, createCoreDoor, type CoreEvent, type CoreHabit } from "./door";

/** Un habit de doublure : retient ce qu'on lui envoie, rend ce qu'on lui pose. */
function fakeHabit(overrides: Partial<CoreHabit> = {}) {
  let emit: (eventJson: string) => void = () => {};
  const habit: CoreHabit = {
    start: vi.fn(async () => 0),
    dispatch: vi.fn(async () =>
      JSON.stringify({ status: "ok", domain: "capabilities", type: "resolve", data: { capabilities: [], missing: [], newestMissingSince: null } }),
    ),
    subscribe: vi.fn((listener) => {
      emit = listener;
    }),
    ...overrides,
  };
  return { habit, emit: (eventJson: string) => emit(eventJson) };
}

describe("la porte du cœur", () => {
  it("démarre une seule fois, et ne s'abonne à l'habit qu'une fois", async () => {
    const { habit } = fakeHabit();
    const door = createCoreDoor(habit);
    expect(await door.start({ databasePath: "/data/core.db" })).toEqual({ started: true });
    expect(await door.start()).toEqual({ started: true });
    expect(habit.start).toHaveBeenCalledTimes(1);
    expect(habit.start).toHaveBeenCalledWith(JSON.stringify({ databasePath: "/data/core.db" }));
    expect(habit.subscribe).toHaveBeenCalledTimes(1);
  });

  it("dit pourquoi le cœur n'a pas démarré, sans s'abonner", async () => {
    const { habit } = fakeHabit({ start: async () => 2 });
    expect(await createCoreDoor(habit).start()).toEqual({ started: false, failure: "storage" });
    expect(habit.subscribe).not.toHaveBeenCalled();
    const unknown = fakeHabit({ start: async () => 42 });
    expect(await createCoreDoor(unknown.habit).start()).toEqual({ started: false, failure: "unknown" });
  });

  it("un échec s'oublie : le démarrage suivant réessaie, puis ne recommence plus", async () => {
    const codes = [2, 0];
    const { habit } = fakeHabit({ start: vi.fn(async () => codes.shift() ?? 1) });
    const door = createCoreDoor(habit);
    expect([await door.start(), await door.start(), await door.start()]).toEqual([{ started: false, failure: "storage" }, { started: true }, { started: true }]);
    expect(habit.start).toHaveBeenCalledTimes(2);
    expect(habit.subscribe).toHaveBeenCalledTimes(1);
  });

  it("envoie l'intention en JSON et rend la réponse lue", async () => {
    const { habit } = fakeHabit({ dispatch: vi.fn(async () => '{"status":"refused","code":"timeout"}') });
    const reply = await createCoreDoor(habit).dispatch({ domain: "session", type: "serverInfo", baseUrl: "http://jellyfin.test" });
    expect(reply).toEqual({ status: "refused", code: "timeout" });
    expect(habit.dispatch).toHaveBeenCalledWith('{"domain":"session","type":"serverInfo","baseUrl":"http://jellyfin.test"}');
  });

  it("une réponse illisible est un refus, jamais une erreur", async () => {
    const { habit } = fakeHabit({ dispatch: async () => "pas du JSON" });
    expect(await createCoreDoor(habit).dispatch({ domain: "probe", type: "cards", count: 1 })).toEqual({ status: "refused", code: "unreadable_reply" });
  });

  it("répartit les évènements aux écouteurs, jusqu'à leur désabonnement", async () => {
    const { habit, emit } = fakeHabit();
    const door = createCoreDoor(habit);
    await door.start();
    const seen: CoreEvent[] = [];
    const unsubscribe = door.subscribe((event) => seen.push(event));
    const event: CoreEvent = { domain: "session", type: "serverIdentified", baseUrl: "http://jellyfin.test", serverId: "abc", ready: true };
    emit(JSON.stringify(event));
    emit("pas du JSON");
    unsubscribe();
    emit(JSON.stringify(event));
    expect(seen).toEqual([event]);
  });

  it("`ask` rend les données typées de l'intention, ou le code du refus", async () => {
    const door = createCoreDoor(fakeHabit().habit);
    const resolved = await ask(door, { domain: "capabilities", type: "resolve", source: { version: "1.23.0" } });
    // Le type de `data` est celui de la règle : `newestMissingSince` existe sans conversion.
    expect(resolved.ok && resolved.data.newestMissingSince).toBeNull();
    const refused = createCoreDoor(fakeHabit({ dispatch: async () => '{"status":"refused","code":"timeout"}' }).habit);
    expect(await ask(refused, { domain: "probe", type: "cards", count: 1 })).toEqual({ ok: false, code: "timeout" });
    // Une réponse d'un autre domaine que la question n'est jamais lue comme la sienne.
    expect(await ask(door, { domain: "probe", type: "cards", count: 1 })).toEqual({ ok: false, code: "mismatched_reply" });
  });
});
