import { createRequire } from "node:module";
import { describe, expect, it } from "vitest";
import { readSharedText, releaseFileImportPath, sharedAudioFiles } from "@tentacle-tv/shared/octave/mode";
import { sealImportPath, unseal } from "./sealedShare";

const { extractExpoPathFromURL } = createRequire(import.meta.url)("expo-router/build/fork/extractPathFromURL.js") as {
  extractExpoPathFromURL: (prefixes: string[], url: string) => string;
};

/** Le vrai trajet d'un lien dans expo-router : son adresse extraite, lue, puis chaque valeur redécodée par `useLocalSearchParams`. */
function received(url: string): Record<string, string[]> {
  const query = new URL(extractExpoPathFromURL([], url), "https://phony.example").searchParams;
  const again = (value: string) => { try { return decodeURIComponent(value); } catch { return value; } };
  return Object.fromEntries([...new Set(query.keys())].map((key) => [key, unseal(query.getAll(key).map(again))]));
}
const share = (text: string) => `tentacle://octave/import?shared=${encodeURIComponent(text)}`;

describe("ce qu'on partage vers l'app arrive entier", () => {
  it("Shazam, un artiste avec « & » : le lien et le titre survivent (perdus sans le sceau)", () => {
    const text = "J'ai utilisé Shazam pour découvrir Mrs. Robinson de Simon & Garfunkel. https://www.shazam.com/track/1/mrs-robinson";
    expect(received(share(text)).shared).not.toEqual([text]);
    const kept = received(sealImportPath(share(text))).shared![0]!;
    expect(kept).toBe(text);
    expect(readSharedText(kept)).toMatchObject({ kind: "searchTrack", local: { title: "Mrs. Robinson", artist: "Simon & Garfunkel" } });
  });
  it("tout signe qui trompe une adresse", () => {
    for (const text of ["100% #1 = a+b ? c~~d", "Déjà vu\nhttps://x.y/?a=1&b=%2541", "日本 🎵 ~~", "%"]) expect(received(sealImportPath(share(text))).shared).toEqual([text]);
  });
  it("Android : des documents de l'app Fichiers gardent leur adresse exacte", () => {
    const files = ["content://com.android.externalstorage.documents/document/primary%3AMusic%2F01%20Intro.mp3", "content://media/external/audio/media/36"];
    const url = `tentacle://octave/import?${files.map((uri, i) => `file=${encodeURIComponent(uri)}&fileName=${encodeURIComponent(`R&B ${i}.mp3`)}&fileType=audio%2Fmpeg`).join("&")}`;
    expect(sharedAudioFiles(received(sealImportPath(url)))).toEqual(files.map((uri, i) => ({ uri, name: `R&B ${i}.mp3`, type: "audio/mpeg" })));
  });
  it("iOS : un document remis à l'app", () => {
    const uri = "file:///private/var/Inbox/Simon%20%26%20Garfunkel%20-%2001.m4a";
    expect(sharedAudioFiles(received(sealImportPath(releaseFileImportPath(uri)!)))).toEqual([{ uri, name: "Simon & Garfunkel - 01.m4a", type: "" }]);
  });
  it("les autres adresses, et une valeur sans sceau, passent telles quelles", () => {
    for (const path of ["tentacle://octave/search?q=a%20b", "/media/1?file=x%20y", "/", "https://x.y/octave/import?shared=a"]) expect(sealImportPath(path)).toBe(path);
    expect(unseal("déjà lisible")).toBe("déjà lisible");
    expect(unseal(undefined)).toBeUndefined();
  });
});
