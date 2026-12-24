/**
 * Parité de l'ÉCONOMIE DE DONNÉES avec le cœur Rust
 * (`core/crates/tentacle-core/src/accounts/settings_catalog/data_saver.rs` › `resolve_data_saver`) — cas
 * communs `core/parity/accounts/dataSaver.cases.json`. L'entrée est ce qui est gardé (`tentacle_data_saver`,
 * lu comme `read` le lit : « on », « off », sinon « auto ») et la qualité du lien.
 */
import { describe } from "vitest";
import { parityCases } from "@tentacle-tv/core/parity";
import { resolveDataSaver, type DataSaverSetting } from "./dataSaver";

const read = (raw: string | null): DataSaverSetting => (raw === "on" || raw === "off" ? raw : "auto");

const INPUTS: Array<[string | null, boolean]> = [];
for (const raw of [null, "auto", "on", "off", "ON", "", "1"]) for (const slow of [false, true]) INPUTS.push([raw, slow]);

describe("économie de données — parité", () => {
  parityCases(
    "accounts/dataSaver.cases.json",
    INPUTS.map((input, index) => ({ name: `cas ${index + 1}`, input })),
    ([raw, slow]) => resolveDataSaver(read(raw), slow),
  );
});
