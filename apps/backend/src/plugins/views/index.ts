/**
 * Le contrat d'interface déclaratif des extensions (v1) — voir `viewContract.ts`
 * et `docs/EXTENSIONS-VUES.md`.
 */
export * from "./viewContract";
export * from "./viewContractNodes";
export {
  readActionResult, readMorePage, readPluginViewsMeta, readViewDocument, type ViewSource,
} from "./viewDocument";
export { readAction, readDo } from "./viewActions";
export {
  fillPathTemplate, isUnderPluginRoot, pluginRoot, readExternalUrl, readImageSource, readPathTemplate,
  readViewPath, templateKeys, viewQuery, viewRequestUrl,
} from "./viewPath";
export { VIEW_MAX_DEPTH, VIEW_MAX_NODES } from "./viewNodes";
