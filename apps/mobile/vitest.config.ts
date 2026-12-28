import { createRequire } from "node:module";
import { dirname } from "node:path";
import { defineConfig } from "vitest/config";

// Les modules PURS (routeur de moteur, correspondance des pistes) se testent sans React Native : ils n'importent ni
// `react-native` ni `expo`. Un crochet se monte pour de vrai avec UN SEUL React, celui de `react-dom` : le dépôt en installe
// plusieurs copies (même réglage que `packages/api-client/vitest.config.ts`).
const reactDom = dirname(createRequire(import.meta.url).resolve("react-dom/package.json"));
const react = dirname(createRequire(`${reactDom}/`).resolve("react/package.json"));

export default defineConfig({
  resolve: { alias: [{ find: /^react(\/.*)?$/, replacement: `${react}$1` }] },
  test: {
    include: ["src/**/*.test.ts", "app.config.test.ts", "androidR8.test.ts"],
    environment: "node",
    server: { deps: { inline: [/@tanstack\/react-query/] } },
  },
});
