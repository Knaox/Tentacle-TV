/**
 * Les textes qu'une TV n'affiche jamais ne partent pas dans l'app Android :
 * l'administration, le site, le bureau, le mobile et Octave. Chaque espace de
 * noms est retiré de `shared/src/i18n/locales/<langue>/index.ts` à la
 * construction ; les fichiers eux-mêmes ne changent pas.
 *
 * Un espace n'entre dans cette liste que si aucun fichier atteint par l'app ne
 * le nomme : l'essai `tv-core/src/render/tvLocales.test.ts` le vérifie.
 */
const UNUSED_NAMESPACES = [
  "adminDatabaseMigration", "adminInvites", "adminMetadata", "adminOverview", "adminPlugins", "adminRecommended",
  "adminServices", "disclaimer", "downloads", "easterEggs", "extensionViews", "familyAdmin", "familyDirect", "familyMobile",
  "familyRightsSummary", "familyWeb", "homeMobile", "libraryDelete", "mueAdmin", "mueDownloads", "mueOctave", "mueSettings",
  "musicFavorites", "musicImport", "musicLists", "musicOffline", "musicPlaylistMembers", "musicReleases", "musicShare",
  "notices", "octaveShell", "profilePicker", "remoteAccess", "remoteAccessHelp", "segmentPlugins", "serverLinks",
  "settingsWeb", "setupWizard", "share", "stats", "statsPublic", "statsShare", "titleMobile", "userRights", "watchTogether",
  "whatsNew",
];
const LOCALE_INDEX = /[\\/]i18n[\\/]locales[\\/]\w+[\\/]index\.ts$/;

module.exports = function tvLocales({ types: t }) {
  const unused = new Set(UNUSED_NAMESPACES);
  return {
    name: "tentacle-tv-locales",
    visitor: {
      Program: {
        enter(program, state) {
          if (state.file.opts.caller?.platform !== "android" || !LOCALE_INDEX.test(state.file.opts.filename ?? "")) return;
          program.node.body = program.node.body.filter((node) => !(t.isImportDeclaration(node) && unused.has(node.specifiers[0]?.local.name)));
          for (const node of program.node.body) {
            if (!t.isExportDefaultDeclaration(node) || !t.isObjectExpression(node.declaration)) continue;
            node.declaration.properties = node.declaration.properties.filter((p) => !(t.isObjectProperty(p) && unused.has(p.key.name)));
          }
          program.scope.crawl();
        },
      },
    },
  };
};
module.exports.UNUSED_NAMESPACES = UNUSED_NAMESPACES;
