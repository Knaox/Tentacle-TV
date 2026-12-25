/**
 * Parité de la connectivité avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/health/connectivity.rs`) : intentions
 * `library.connectivityCase`, `connectivityNotice`, `connectivityEpisode`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  connectivityCaseOf, connectivityCopy, connectivityNoticeOf, nextConnectivityEpisode, type ConnectivityReason,
} from "./connectivityCase";

const REASONS = ["network", "timeout", "backend", "jellyfin", null, "autre chose", ""];

const NOTICES: ParityInput<{ offlineAuto: boolean; reason: string | null; episode: number; doneOccasion: string | null }>[] = [];
for (const offlineAuto of [true, false]) {
  for (const reason of REASONS) {
    for (const doneOccasion of [null, "3:device", "3:server", "3:jellyfin", "2:server"]) {
      NOTICES.push({
        name: `${offlineAuto ? "hors ligne automatique" : "en ligne ou hors ligne choisi"}, cause ${String(reason)}, déjà dit ${String(doneOccasion)}`,
        input: { offlineAuto, reason, episode: 3, doneOccasion },
      });
    }
  }
}

describe("connectivité — parité", () => {
  parityCases(
    "library/connectivity-case.cases.json",
    REASONS.map((reason) => ({ name: `cause ${String(reason)}`, input: { reason } })),
    ({ reason }) => {
      const kind = connectivityCaseOf(reason as ConnectivityReason);
      return { kind, copy: kind ? connectivityCopy(kind) : null };
    },
  );
  parityCases("library/connectivity-notice.cases.json", NOTICES, ({ offlineAuto, reason, episode, doneOccasion }) =>
    connectivityNoticeOf({ offlineAuto, reason: reason as ConnectivityReason, episode }, doneOccasion),
  );
  parityCases(
    "library/connectivity-episode.cases.json",
    [true, false].flatMap((wasOfflineAuto) =>
      [true, false].map((isOfflineAuto) => ({
        name: `avant ${wasOfflineAuto}, maintenant ${isOfflineAuto}`,
        input: { episode: 4, wasOfflineAuto, isOfflineAuto },
      })),
    ),
    ({ episode, wasOfflineAuto, isOfflineAuto }) => nextConnectivityEpisode(episode, wasOfflineAuto, isOfflineAuto),
  );
});
