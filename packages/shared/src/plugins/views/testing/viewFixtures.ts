/**
 * Des vues d'EXEMPLE, telles qu'une extension les sert — pour les tests et la
 * parité avec le cœur Rust. Elles servent aussi de modèle aux auteurs
 * d'extension. Jamais miroitées (sous-dossier de test).
 */

const retry = (id: string) => ({
  id: "retry",
  label: "Relancer",
  icon: "refresh",
  do: { kind: "call", method: "POST", path: "/music/pending/{operationId}/retry", params: { operationId: id } },
});

const cancel = (id: string) => ({
  id: "cancel",
  label: "Abandonner",
  icon: "trash",
  tone: "danger",
  confirm: { title: "Abandonner la demande ?", text: "Elle quitte la file.", confirm: "Abandonner" },
  do: { kind: "call", method: "DELETE", path: "/music/pending/{operationId}", params: { operationId: id }, after: "refresh" },
});

/** « Mes demandes » de Sillon : onglets d'état, lignes avec action principale et détail, relecture toutes les 10 s. */
export const REQUESTS_VIEW = {
  contract: 1,
  title: "Mes demandes",
  subtitle: "La musique que Sillon range pour vous",
  state: { status: "pending", lang: "doit-disparaitre" },
  refreshMs: 10000,
  toolbar: [{ id: "reload", label: "Actualiser", icon: "refresh", do: { kind: "refresh" } }],
  body: [
    { kind: "tabs", param: "status", selected: "pending", tabs: [{ value: "pending", label: "En cours", badge: { label: "2", tone: "info" } }, { value: "failed", label: "Échouées" }] },
    {
      kind: "list",
      total: 2,
      items: [
        {
          id: "op-1",
          title: "Random Access Memories",
          subtitle: "Daft Punk",
          text: "Lidarr le cherche.\nAlbum demandé à Lidarr : « Random Access Memories »",
          image: "/images/cover/op-1.jpg",
          badges: [{ label: "Lidarr", tone: "info" }],
          meta: ["13 titres", "Demandé hier"],
          progress: { value: 0.4, label: "40 %", etaSec: 120, at: 1794600000000 },
          primary: retry("op-1"),
          actions: [cancel("op-1")],
          detail: [{ kind: "facts", rows: [{ label: "Disque 1", value: "Importé", tone: "success" }] }],
        },
        {
          id: "op-2",
          title: "Discovery",
          subtitle: "Daft Punk",
          image: { src: "https://image.tmdb.org/t/p/w300/x.jpg", alt: "Pochette" },
          progress: { value: null, etaSec: 5 },
          actions: [cancel("op-2")],
        },
      ],
      empty: { icon: "music", title: "Aucune demande", text: "Aimez un titre absent : Sillon le demande." },
      more: { path: "/views/requests/more", params: { cursor: "c2" } },
      select: { actions: [{ id: "cancelAll", label: "Abandonner", tone: "danger", do: { kind: "call", method: "POST", path: "/music/pending/bulk-cancel" } }, { id: "nope", label: "Vue", do: { kind: "refresh" } }] },
    },
  ],
};

/** L'administration de Sillon : tuiles, formulaire, étapes, code à copier, tableau des droits par compte. */
export const ADMIN_VIEW = {
  contract: 1,
  title: "Sillon",
  state: { tab: "services" },
  body: [
    { kind: "tabs", param: "tab", style: "segmented", selected: "services", tabs: [{ value: "overview", label: "Vue d'ensemble" }, { value: "services", label: "Services" }] },
    { kind: "stats", items: [{ label: "En attente", value: "3", tone: "warning" }, { label: "Importés", value: "128", hint: "ce mois-ci" }] },
    { kind: "notice", tone: "warning", title: "Lidarr injoignable", text: "Vérifiez l'adresse.", actions: [] },
    {
      kind: "section",
      title: "Lidarr",
      children: [
        {
          kind: "form",
          id: "lidarr",
          fields: [
            { key: "url", kind: "url", label: "Adresse", placeholder: "http://lidarr:8686", required: true, value: "http://lidarr:8686" },
            { key: "apiKey", kind: "secret", label: "Clé d'API", required: true, secretSet: true, value: "ne-redescend-jamais" },
            { key: "quality", kind: "select", label: "Profil", value: "flac", options: [{ value: "flac", label: "FLAC" }, { value: "mp3", label: "MP3", disabled: true, hint: "Déconseillé" }] },
            { key: "upgrades", kind: "toggle", label: "Améliorations", value: true },
            { key: "limit", kind: "number", label: "Limite", value: 5, min: 0, max: 100, step: 1 },
          ],
          submit: { id: "save", label: "Enregistrer", tone: "primary", do: { kind: "call", method: "PUT", path: "/admin/lidarr/config" } },
          secondary: [{ id: "test", label: "Tester", do: { kind: "call", method: "POST", path: "/admin/lidarr/test", after: "none" } }],
        },
        {
          kind: "steps",
          items: [
            { title: "Connexion", state: "done" },
            { title: "Webhook", state: "current", text: "Collez cette adresse dans Lidarr.", children: [{ kind: "code", text: "https://exemple/api/plugins/sillon/webhooks/lidarr", copy: true }] },
            { title: "Import", state: "todo" },
          ],
        },
        { kind: "facts", rows: [{ label: "Version", value: "2.9.6" }, { label: "État", value: "Joignable", tone: "success" }] },
      ],
    },
    {
      kind: "table",
      columns: [{ key: "user", label: "Compte" }, { key: "allowed", label: "Peut demander" }, { key: "limit", label: "Limite", align: "end" }],
      rows: [
        {
          id: "user-1",
          cells: [
            "Knaoxtest",
            { control: { key: "allowed", kind: "toggle", label: "Peut demander", value: true, change: { id: "allow", label: "Peut demander", do: { kind: "call", method: "PUT", path: "/admin/rights/{userId}", params: { userId: "user-1" } } } } },
            { text: "10 / semaine", badge: { label: "Défaut" } },
            "surnuméraire",
          ],
          actions: [{ id: "reset", label: "Réinitialiser", do: { kind: "call", method: "DELETE", path: "/admin/rights/{userId}", params: { userId: "user-1" } } }],
        },
        { id: "user-2", cells: [] },
      ],
      empty: { title: "Aucun compte" },
    },
    { kind: "actions", items: [{ id: "docs", label: "Documentation", icon: "external", do: { kind: "external", url: "https://wiki.servarr.com/lidarr" } }] },
    { kind: "divider" },
  ],
};

const DELETE_WITH_SEASONS = {
  id: "delete",
  label: "Supprimer",
  tone: "danger",
  confirm: {
    title: "Supprimer la série ?",
    confirm: "Supprimer",
    fields: [
      { key: "seasons", kind: "multiselect", label: "Saisons", value: ["1"], options: [{ value: "1", label: "Saison 1" }, { value: "2", label: "Saison 2", disabled: true, hint: "Déjà demandée" }] },
      { key: "files", kind: "toggle", label: "Supprimer aussi les fichiers" },
    ],
  },
  do: { kind: "call", method: "POST", path: "/requests/{key}/delete", params: { key: "tv:1399" } },
};

/** Un hub à la Vigie : carrousel, filtres en sections, grille d'affiches avec sujet, calendrier, note, en-tête. */
export const HUB_VIEW = {
  contract: 1,
  title: "Découvrir",
  state: { sort: "popular", q: "" },
  refreshMs: 60000,
  body: [
    { kind: "carousel", slides: [{ id: "movie:603", title: "Matrix", text: "Un pirate découvre la vérité.", backdrop: "https://image.tmdb.org/t/p/w1280/b.jpg", subject: "movie:603", actions: [{ id: "req", label: "Demander", tone: "primary", do: { kind: "call", method: "POST", path: "/request", body: { key: "movie:603" } } }] }] },
    {
      kind: "filters",
      resultCount: 128,
      live: false,
      sections: [
        { fields: [{ key: "q", kind: "search", label: "Rechercher", placeholder: "Un titre", debounceMs: 220 }] },
        {
          title: "Plateformes",
          summary: "2 choisies",
          collapsed: true,
          fields: [{ key: "providers", kind: "multiselect", label: "Plateformes", value: ["8"], options: [{ value: "8", label: "Netflix", image: "/logos/8.png" }, { value: "337", label: "Disney+" }] }],
        },
        { title: "Note", fields: [{ key: "vote", kind: "slider", label: "Note minimale", min: 0, max: 10, step: 0.5, value: 6.5 }, { key: "years", kind: "range", label: "Années", min: 1900, max: 2030, value: [1990, 2020] }] },
        { title: "Doublon", fields: [{ key: "q", kind: "search", label: "Encore" }] },
      ],
    },
    {
      kind: "grid",
      layout: "poster",
      total: 128,
      items: [
        {
          id: "movie:603",
          title: "Matrix",
          subtitle: "1999",
          image: "https://image.tmdb.org/t/p/w342/m.jpg",
          rating: 8.2,
          subject: "movie:603",
          band: { label: "Demandé", tone: "success", value: 0.5 },
          lines: ["Au cinéma", "Il manque 2 saisons"],
          logos: [{ label: "Netflix", image: "/logos/8.png" }, { label: "Canal Plus" }],
          badges: [{ label: "4K", tone: "info" }],
          open: { id: "open", label: "Voir", do: { kind: "view", path: "/views/title", params: { key: "movie:603" }, as: "sheet" } },
          primary: { id: "trailer", label: "Bande-annonce", icon: "play", do: { kind: "title", act: "trailer", title: "movie:603" } },
          actions: [DELETE_WITH_SEASONS, { id: "rate", label: "Noter", do: { kind: "title", act: "rate", title: "movie:603" } }],
        },
      ],
      select: { actions: [{ id: "bulk", label: "Supprimer", do: { kind: "call", method: "POST", path: "/requests/bulk-delete" } }] },
      seeAll: { id: "all", label: "Tout voir", do: { kind: "state", set: { tab: "catalog" } } },
    },
    {
      kind: "calendar",
      mode: "week",
      param: "week",
      value: "2026-W46",
      title: "Semaine du 9 novembre",
      prev: "2026-W45",
      next: "2026-W47",
      today: "2026-W46",
      events: [{ id: "tv:1399-s9", date: "2026-11-20", time: "21:00", title: "Game of Thrones", subtitle: "Saison 9", tone: "info", subject: "tv:1399", open: { id: "o", label: "Ouvrir", do: { kind: "title", act: "open", title: "tv:1399" } } }],
    },
    {
      kind: "rating",
      label: "Votre note",
      value: 7,
      submit: { id: "rate", label: "Noter", do: { kind: "call", method: "PUT", path: "/titles/{key}/rating", params: { key: "movie:603" } } },
      clear: { id: "unrate", label: "Retirer", do: { kind: "call", method: "DELETE", path: "/titles/{key}/rating", params: { key: "movie:603" } } },
    },
    { kind: "header", title: "Matrix", backdrop: "/images/backdrop/603.jpg", meta: ["1999", "2 h 16"], text: "Un pirate découvre la vérité.", subject: "movie:603", open: { id: "o", label: "Ouvrir", do: { kind: "open", target: { kind: "page", path: "/discover", params: { media: "movie:603" } } } }, actions: [] },
    { kind: "text", text: "Une longue biographie…", clamp: 4 },
  ],
};
