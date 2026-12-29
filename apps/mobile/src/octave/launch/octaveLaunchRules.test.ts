import { describe, expect, it } from "vitest";
import { decideMobileOctaveLaunch, octaveOwnerOf, readLaunchMirror } from "./octaveLaunchRules";

const USER = JSON.stringify({ Id: "u1", Name: "Knaoxtest" });
const OWNER = "https://srv|u1";
const base = { tentacle_server_url: "https://srv", tentacle_user: USER };

describe("lancement du mobile en Octave", () => {
  it("quitté en Octave : lancement dans Octave, sur l'ACCUEIL d'Octave — jamais la page gardée (lot « fl »)", () => {
    expect(decideMobileOctaveLaunch({ ...base, tentacle_octave_mode: "1" })).toEqual({ inOctave: true, path: "/octave", owner: OWNER });
  });

  it("quitté en Tentacle : rien ne change (animation d'ouverture comprise)", () => {
    const launch = decideMobileOctaveLaunch({ ...base });
    expect(launch.inOctave).toBe(false);
    expect(launch.path).toBeNull();
  });

  it("« Au démarrage, ouvrir » : toujours Tentacle, même quitté en Octave", () => {
    expect(decideMobileOctaveLaunch({ ...base, tentacle_octave_mode: "1", tentacle_octave_startup: "tentacle" }).inOctave).toBe(false);
    expect(decideMobileOctaveLaunch({ ...base, tentacle_octave_startup: "octave" }).inOctave).toBe(true);
    expect(decideMobileOctaveLaunch({ ...base, tentacle_octave_mode: "1", tentacle_octave_startup: "inconnu" }).inOctave).toBe(true);
  });

  it("Octave connu indisponible pour ce compte, ou sans session : Tentacle", () => {
    const mirror = JSON.stringify({ owner: OWNER, available: false });
    expect(decideMobileOctaveLaunch({ ...base, tentacle_octave_mode: "1", tentacle_octave_launch: mirror }).inOctave).toBe(false);
    expect(decideMobileOctaveLaunch({ tentacle_server_url: "https://srv", tentacle_octave_mode: "1" }).inOctave).toBe(false);
  });

  it("la photographie d'une AUTRE identité ne ferme rien", () => {
    const mirror = JSON.stringify({ owner: "https://srv|u2", available: false });
    expect(decideMobileOctaveLaunch({ ...base, tentacle_octave_mode: "1", tentacle_octave_launch: mirror }).inOctave).toBe(true);
  });

  it("valeurs illisibles : jamais une exception", () => {
    expect(octaveOwnerOf("https://srv", "{pas du json")).toBeNull();
    for (const raw of [null, undefined, "[", "null", "1", '{"owner":"a"}', '{"owner":1,"available":true}']) expect(readLaunchMirror(raw)).toBeNull();
    expect(decideMobileOctaveLaunch({ ...base, tentacle_octave_mode: "1", tentacle_octave_launch: "[" }).path).toBe("/octave");
  });
});
