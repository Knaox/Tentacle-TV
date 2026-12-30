import type { MediaStream } from "@tentacle-tv/shared";
import { describe, expect, it } from "vitest";
import { trackLanguage, trackNames, type TrackSource } from "./trackNames";

/** Les mots de l'app, tels que `fr` les dit. */
const WORDS: Record<string, string> = {
  "player:tv.trackVersion": "{{language}} {{version}}", "player:tv.trackForced": "{{language}}, forcés",
  "player:tv.trackHearing": "{{language}}, malentendants", "player:tv.trackDescribed": "{{language}}, audiodescription",
  "player:tv.trackCommentary": "{{language}}, commentaire", "player:tv.stereo": "Stéréo", "player:tv.mono": "Mono", "player:tv.english": "Anglais",
  "player:panels.trackDefault": "Par défaut", "player:panels.trackForced": "Forcé", "player:panels.trackExternal": "Externe",
  "preferences:langFr": "Français", "preferences:langJa": "Japonais",
};
const t = (key: string, options: Record<string, unknown> = {}) =>
  (WORDS[key] ?? String(options.defaultValue ?? key)).replace(/{{(\w+)}}/g, (_, name: string) => String(options[name]));

const track = (stream: Partial<MediaStream>, index = 1): TrackSource => ({
  index, label: stream.DisplayTitle ?? stream.Language ?? "Piste", stream: { Type: "Audio", Index: index, Codec: "eac3", IsDefault: false, ...stream } as MediaStream,
});
const names = (...tracks: TrackSource[]) => trackNames(tracks, t, "fr-FR").map((name) => [name.label, name.detail].filter(Boolean).join(" | "));

describe("une piste audio", () => {
  it("dit sa langue, puis ce qu'on entend", () => {
    expect(names(track({ Language: "eng", Channels: 8, DisplayTitle: "English - Dolby Digital+ - Atmos" }))).toEqual(["Anglais | Dolby Atmos"]);
    expect(names(track({ Language: "jpn", Channels: 6 }), track({ Language: "fre", Channels: 2 }))).toEqual(["Japonais | 5.1", "Français | Stéréo"]);
    expect(names(track({ Language: "fre" }))).toEqual(["Français"]);
  });

  it("dit la version que le fichier annonce ; le Québec vaut VFQ", () => {
    expect(names(track({ Language: "fre", Channels: 6, Title: "VFF" }))).toEqual(["Français VFF | 5.1"]);
    expect(names(track({ Language: "fra", Title: "Français (Canada)" }))).toEqual(["Français VFQ"]);
  });

  it("dit l'audiodescription et le commentaire", () => {
    expect(names(track({ Language: "fre", Title: "Audiodescription" }))).toEqual(["Français, audiodescription"]);
    expect(names(track({ Language: "eng", Title: "Director's commentary" }))).toEqual(["Anglais, commentaire"]);
  });
});

describe("des sous-titres", () => {
  const sub = (stream: Partial<MediaStream>, index = 3) => track({ Type: "Subtitle", Codec: "subrip", ...stream }, index);

  it("disent leur langue, et s'ils sont forcés ou pour malentendants", () => {
    expect(names(sub({ Language: "fre" }), sub({ Language: "fre", IsForced: true }), sub({ Language: "eng", Title: "SDH" })))
      .toEqual(["Français", "Français, forcés", "Anglais, malentendants"]);
  });

  it("deux jumelles disent leur format, s'il suffit ; sinon ce que le fichier en dit", () => {
    expect(names(sub({ Language: "fre", Codec: "subrip" }), sub({ Language: "fre", Codec: "pgssub" }, 4))).toEqual(["Français | SRT", "Français | PGS"]);
    expect(names(track({ Language: "fre", Channels: 6, Codec: "ac3" }), track({ Language: "fre", Channels: 6, Codec: "dts" }, 2)))
      .toEqual(["Français | 5.1 · Dolby Digital", "Français | 5.1 · DTS"]);
    expect(names(sub({ Language: "fre", DisplayTitle: "Complets - SUBRIP" }), sub({ Language: "fre", DisplayTitle: "Chansons - SUBRIP" }, 4)))
      .toEqual(["Français | Complets · SRT", "Français | Chansons · SRT"]);
  });
});

describe("une langue", () => {
  it("inconnue de l'app, garde son nom ou son code ; sans langue, la piste garde son titre", () => {
    expect(trackLanguage("fre", t, "fr-FR")).toBe("Français");
    expect(trackLanguage("xyz", t, "fr-FR")).toBe("XYZ");
    expect(names(track({ Title: "Piste isolée" }), track({ DisplayTitle: "Musique - FLAC" }, 2))).toEqual(["Piste isolée", "Musique"]);
  });
});
