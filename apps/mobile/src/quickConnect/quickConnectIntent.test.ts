import { describe, expect, it } from "vitest";
import { quickConnectIntentPath } from "./quickConnectIntent";

describe("un lien de QR remis par le système (S1205)", () => {
  it("le schéma de l'app ouvre « Connecter un appareil », le lien entier en paramètre", () => {
    const link = "tentacle://quick-connect#v=1&c=K7QF2M9H&k=AbCdEfGhIjKlMnOpQrStUvWxYz0123456789-_AbCdE";
    expect(quickConnectIntentPath(link)).toBe(`/quick-connect?link=${encodeURIComponent(link)}`);
  });

  it("tout autre lien passe tel quel (Octave, un fichier, un lien mal formé)", () => {
    expect(quickConnectIntentPath("tentacle://octave/playlist/1")).toBeNull();
    expect(quickConnectIntentPath("tentacle://quick-connect#v=2&c=482913")).toBeNull();
    expect(quickConnectIntentPath("file:///tmp/a.mp3")).toBeNull();
  });
});
