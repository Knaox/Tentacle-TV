/**
 * Parité de `withDirectApiKey` avec le cœur Rust
 * (`core/crates/tentacle-core/src/jellyfin/api_key.rs`) : les mêmes adresses,
 * le même jeton posé — cas communs `core/parity/jellyfin/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { withDirectApiKey } from "./directAuth";

interface Input {
  url: string;
  token: string;
}

const INPUTS: ParityInput<Input>[] = [
  { name: "adresse sans paramètre", input: { url: "https://jellyfin.test/Videos/1/stream", token: "abc123" } },
  { name: "adresse avec des paramètres", input: { url: "https://jellyfin.test/Videos/1/master.m3u8?MediaSourceId=1&Static=true", token: "abc123" } },
  { name: "un api_key déjà là est retiré", input: { url: "https://jellyfin.test/Videos/1/master.m3u8?api_key=vieux&MediaSourceId=1", token: "neuf" } },
  { name: "un ApiKey déjà là est remplacé", input: { url: "https://jellyfin.test/x?ApiKey=vieux", token: "neuf" } },
  { name: "toute casse de la clé est retirée", input: { url: "https://jellyfin.test/x?a=1&APIKEY=vieux&Api_Key=autre&b=2", token: "neuf" } },
  { name: "un paramètre qui ne fait que contenir le mot reste", input: { url: "https://jellyfin.test/x?my_api_key=1&apikeys=2", token: "neuf" } },
  { name: "les paramètres gardent leur encodage d'origine", input: { url: "https://jellyfin.test/x?Tag=a%2Fb&Name=l%27%C3%A9t%C3%A9+chaud", token: "neuf" } },
  { name: "le jeton est encodé", input: { url: "https://jellyfin.test/x", token: "a b&c=d/é" } },
  { name: "des séparateurs vides ne laissent rien", input: { url: "https://jellyfin.test/x?&&a=1&", token: "neuf" } },
  { name: "un point d'interrogation seul", input: { url: "https://jellyfin.test/x?", token: "neuf" } },
  { name: "un second point d'interrogation reste dans les paramètres", input: { url: "https://jellyfin.test/x?a=1?b=2", token: "neuf" } },
  { name: "une adresse relative (proxy)", input: { url: "/Videos/1/stream.mkv?Static=true&api_key=vieux", token: "neuf" } },
  { name: "un jeton vide", input: { url: "https://jellyfin.test/x?a=1", token: "" } },
];

describe("jeton d'une adresse directe — parité", () => {
  parityCases("jellyfin/direct_api_key.cases.json", INPUTS, ({ url, token }) => withDirectApiKey(url, token));
});
