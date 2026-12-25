/**
 * Parité des adresses du média avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/engine/provider.rs`) : ce sont les
 * routes du serveur Tentacle, dont le contrat est gelé.
 */
import { describe } from "vitest";
import type { FileRow } from "./store";
import { mediaUrl, preparedReleaseUrl } from "./worker";

import { parityCases } from "@tentacle-tv/core/parity";

const BASE: FileRow = {
  id: 1, itemId: "0123456789abcdef0123456789abcdef", mediaSourceId: "fedcba9876543210fedcba9876543210", variant: "original",
  preset: null, relPath: "media/x/original.mkv", expectedSize: 4000, bytesDone: 0, status: "queued", errorCode: null,
  audioStreamIndex: null, burnSubtitleIndex: null, subtitlesJson: null, retryCount: 0, lastErrorAt: null, nextRetryAt: null,
  phase: null, subtitlesDone: null, sourcePath: null,
};
const FILES: Array<Partial<FileRow>> = [
  {}, { variant: "light" }, { variant: "light", preset: "p1080" }, { variant: "light", preset: "p480", audioStreamIndex: 2 },
  { variant: "light", preset: "pmax", burnSubtitleIndex: 0 }, { variant: "light", preset: "p720", audioStreamIndex: 0, burnSubtitleIndex: 7 },
  { variant: "original", sourcePath: "/api/music/stream/abc?quality=original" }, { variant: "light", sourcePath: "/api/plugins/sillon/offline/xyz" },
  { variant: "original", preset: "p720", audioStreamIndex: 3 },
];
const SERVERS = ["https://tentacle.test", "http://192.168.1.10:3001", "https://exemple.test/sous-chemin"];
const TAGS: Array<string | null> = [null, "appareil-1", "étiquette avec espaces & signes/?=+", ""];

const INPUTS: Array<{ name: string; input: { serverUrl: string; file: FileRow; tag: string | null } }> = [];
FILES.forEach((patch, fileIndex) => {
  TAGS.forEach((tag, tagIndex) => {
    const serverUrl = SERVERS[(fileIndex + tagIndex) % SERVERS.length];
    INPUTS.push({ name: `${JSON.stringify(patch)} · étiquette ${JSON.stringify(tag)}`, input: { serverUrl, file: { ...BASE, ...patch }, tag } });
  });
});

describe("adresses du média — parité", () => {
  parityCases("offline/engine.mediaUrl.cases.json", INPUTS, ({ serverUrl, file, tag }) => ({
    url: mediaUrl(serverUrl, file, tag === null ? null : { tag }),
    releaseUrl: preparedReleaseUrl(serverUrl, file),
  }));
});
