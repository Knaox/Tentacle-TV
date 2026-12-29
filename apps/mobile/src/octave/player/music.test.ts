import { beforeEach, expect, it, vi } from "vitest";

/** Le moteur de l'essai : `null` tant qu'il n'est pas lancé, comme la vraie porte avant `bootCore`. */
const core = vi.hoisted(() => ({ door: null as { subscribe: () => () => void } | null, asked: [] as { type: string; do?: string }[], attached: 0, refuses: 0 }));

vi.mock("react-native", () => ({ AppState: { currentState: "active", addEventListener: () => ({ remove: () => undefined }) } }));
vi.mock("@tentacle-tv/api-client", () => ({
  whenCoreDoorSettled: async () => core.door,
  askCore: async (_door: object, intent: { type: string; do?: string }) => {
    core.asked.push(intent);
    return { ok: false, code: "essai" };
  },
}));
vi.mock("@/offline/engineRuntime", () => ({ whenOfflineReady: async () => undefined }));
vi.mock("@tentacle-tv/shared/octave", () => ({ announceUnavailableTrack: () => undefined }));
vi.mock("../../../modules/octave-audio", () => ({
  isOctaveAudioAvailable: () => true,
  onOctavePosition: () => () => undefined,
  attachOctaveAudio: async () => {
    core.attached += 1;
    if (core.refuses > 0) {
      core.refuses -= 1;
      throw new Error("le son ne répond pas");
    }
    return true;
  },
}));

const settle = () => new Promise((done) => setTimeout(done, 0));
const gestures = () => core.asked.filter((one) => one.type === "player").map((one) => one.do);

/** Un lancement de l'app : modules neufs, moteur pas encore là. */
async function launch() {
  vi.resetModules();
  Object.assign(core, { door: null, asked: [], attached: 0, refuses: 0 });
  const [{ music, openMusic }, { markCoreLaunched }] = await Promise.all([import("./music"), import("../../core/coreLaunch")]);
  const bootCore = () => {
    core.door = { subscribe: () => () => undefined };
    markCoreLaunched();
  };
  return { music, openMusic, bootCore };
}

let app: Awaited<ReturnType<typeof launch>>;
beforeEach(async () => { app = await launch(); });

it("app fermée, un titre partagé ouvre Octave AVANT le moteur : la musique se lance quand même", async () => {
  // La page du lien est montée, Octave s'allume, et rien n'est encore relu du disque.
  void app.openMusic();
  await settle();
  app.bootCore();
  await settle();
  app.music.playList([], 0, null);
  await settle();
  expect(gestures()).toEqual(["playList"]);
  expect(core.attached).toBe(1);
});

it("un geste fait avant le moteur part dès qu'il est là", async () => {
  app.music.playList([], 0, null);
  await settle();
  expect(gestures()).toEqual([]);
  app.bootCore();
  await settle();
  expect(gestures()).toEqual(["playList"]);
});

it("une ouverture ratée se retente au geste suivant", async () => {
  app.bootCore();
  core.refuses = 1;
  expect(await app.openMusic()).toBe(false);
  app.music.toggle();
  await settle();
  expect(gestures()).toEqual(["toggle"]);
  expect(core.attached).toBe(2);
});

it("ouverte une fois, elle ne se rouvre pas", async () => {
  app.bootCore();
  await app.openMusic();
  app.music.next();
  app.music.next();
  await settle();
  expect(core.attached).toBe(1);
});
