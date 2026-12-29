import { describe, expect, it } from "vitest";
import { mobileBootPlan } from "../bootIntro/bootIntroRules";
import { DEFAULT_BOOT_INTRO_SETTINGS } from "../bootIntro/bootIntroSettings";
import { decideMobileOctaveLaunch } from "./launch/octaveLaunchRules";
import { octaveRequirementState } from "./registry/octaveRequirement";

/**
 * Règle 16 du lot : un serveur qui ne déclare pas la musique, ou un compte sans accès : Octave est INVISIBLE sur le mobile — ni
 * bascule, ni onglet, ni écran, ni erreur. Qui le dit, et ce qu'une panne n'est pas : `core/…/octave/mode/now_tests.rs`.
 */
describe("Octave absent : le lancement suivant", () => {
  it("ne s'ouvre plus dedans, et garde l'animation d'ouverture", () => {
    // Le moteur a noté l'absence établie dans la photographie (`octave.modeNow`).
    const values = {
      tentacle_server_url: "https://srv", tentacle_user: JSON.stringify({ Id: "u1" }), tentacle_octave_mode: "1",
      tentacle_octave_launch: JSON.stringify({ owner: "https://srv|u1", available: false }),
    };
    const launch = decideMobileOctaveLaunch(values);
    expect(launch.inOctave).toBe(false);
    expect(launch.path).toBeNull();
    expect(mobileBootPlan({ coldStart: true, reducedMotion: false, settings: DEFAULT_BOOT_INTRO_SETTINGS, inOctave: launch.inOctave }).plan).toBe("intro");
  });
});

describe("droits du registre", () => {
  it("donné : affiché ; refusé : masqué ; pas encore connu : rien, on attend", () => {
    expect(octaveRequirementState(true)).toBe("met");
    expect(octaveRequirementState(false)).toBe("unmet");
    expect(octaveRequirementState(null)).toBe("pending");
  });
});
