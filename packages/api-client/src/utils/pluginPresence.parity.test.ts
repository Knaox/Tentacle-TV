/**
 * Parité de « le plugin est présent ET activé » avec le cœur Rust
 * (`core/crates/tentacle-core/src/extensions/search.rs`, `is_plugin_active`)
 * — cas communs `core/parity/extensions/isPluginActive.cases.json`, posés par
 * la porte. Seul le prédicat GÉNÉRIQUE est porté : le cœur ne connaît le nom
 * d'aucune extension.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { isPluginActive, type PluginPresence } from "./pluginPresence";

const LISTS: Array<{ plugins: unknown[]; pluginId: string }> = [
  { plugins: [], pluginId: "guet" },
  { plugins: [{ pluginId: "guet", configEnabled: true }], pluginId: "guet" },
  { plugins: [{ pluginId: "guet", configEnabled: false }], pluginId: "guet" },
  { plugins: [{ pluginId: "guet" }], pluginId: "guet" },
  { plugins: [{ pluginId: "guet", configEnabled: "true" }], pluginId: "guet" },
  { plugins: [{ pluginId: "atlas", configEnabled: true }, { pluginId: "guet", configEnabled: true }], pluginId: "guet" },
  { plugins: [{ pluginId: "Guet", configEnabled: true }], pluginId: "guet" },
];

const INPUTS: ParityInput<{ plugins: unknown[]; pluginId: string }>[] = LISTS.map((input, index) => ({ name: `cas ${index + 1}`, input }));

describe("présence d'une extension — parité", () => {
  parityCases("extensions/isPluginActive.cases.json", INPUTS, ({ plugins, pluginId }) =>
    isPluginActive(plugins as PluginPresence[], pluginId));
});
