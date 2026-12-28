// Soumet une version App Store à l'examen, et la met en vente TOUTE SEULE dès
// l'approbation — le dernier geste manuel du cran « store » côté Apple.
//
// Env requis : ASC_KEY_ID, ASC_ISSUER, ASC_KEY_P8, BUNDLE_ID,
//   PLATFORM (MAC_OS|IOS|TV_OS), VERSION (marketing), CHANGELOG (chemin, les
//   « Nouveautés » attendues). CHANNEL optionnel, comme asc-release-notes.mjs.
// Env optionnel : RELEASE_TYPE (AFTER_APPROVAL par défaut ; MANUAL pour garder
//   la main sur l'instant de la mise en vente).
//
// LE FLUX EN TROIS TEMPS. `appStoreVersionSubmissions` n'existe plus : on ouvre
// un `reviewSubmission` VIDE pour l'app, on y met la version comme
// `reviewSubmissionItem`, puis on passe `submitted: true`. L'ordre est imposé —
// un PATCH avant d'avoir ajouté l'article renvoie 422.
//
// IDEMPOTENT. Une soumission déjà ouverte (READY_FOR_REVIEW) est RÉUTILISÉE :
// en poster une seconde donne 409. Et une version déjà partie en examen ou
// déjà en vente est un succès, pas une erreur — c'est le cas d'un run rejoué.
//
// CONTRÔLÉ AVANT L'ENVOI (lib/release-check.mjs). Juste avant `submitted:
// true`, tout est RELU chez Apple : le nom de la version (une 1.10.2 ouverte
// puis jamais soumise est renommée — elle ne part jamais sous son ancien
// numéro), le build rattaché (le dernier testé, traité, de CETTE version et de
// CETTE plateforme) et les « Nouveautés » fr/en, recalculées depuis le
// changelog comme asc-release-notes.mjs et reposées si elles diffèrent. Un
// écart restant = refus, rien n'est envoyé. Et une soumission déjà en cours
// qui porte une AUTRE version n'est plus un succès silencieux.
//
// BLOQUANT, contrairement aux scripts de notes : c'est la raison d'être du
// cran « store ». Un échec silencieux laisserait croire que c'est publié.
import {
  createAscClient, findApp, ensureAppStoreVersion, findLatestTestedBuild, liveVersion, localePairs,
  setAppStoreNotes, CHANNEL_BY_PLATFORM, EDITABLE_VERSION_STATES, SUBMITTED_VERSION_STATES, versionState,
} from './lib/asc-api.mjs';
import { resolveRefusedItems, submissionItemsOf } from './lib/asc-refused.mjs';
import { describeNotesVersions, loadNotes } from './lib/changelog.mjs';
import { ascNotesProblems, ascSubmissionProblems } from './lib/release-check.mjs';

const {
  ASC_KEY_ID, ASC_ISSUER, ASC_KEY_P8, BUNDLE_ID,
  PLATFORM = 'MAC_OS', VERSION, RELEASE_TYPE = 'AFTER_APPROVAL', CHANGELOG,
} = process.env;
const CHANNEL = process.env.CHANNEL || CHANNEL_BY_PLATFORM[PLATFORM] || null;

if (!VERSION) { console.error('::error::VERSION manquant.'); process.exit(1); }
if (!CHANGELOG) { console.error('::error::CHANGELOG manquant : les « Nouveautés » ne pourraient pas être contrôlées.'); process.exit(1); }

// Une soumission ENCORE OUVERTE, à réutiliser plutôt qu'à doubler : il ne peut
// y en avoir qu'une par plateforme et par app, et en poster une seconde donne
// 409. « UNRESOLVED_ISSUES » est à part : déjà partie, et REFUSÉE. Elle se
// reprend aussi, une fois le build corrigé rattaché (lib/asc-refused.mjs).
const REUSABLE_SUBMISSION_STATES = new Set(['READY_FOR_REVIEW']);
const IN_FLIGHT_SUBMISSION_STATES = new Set(['WAITING_FOR_REVIEW', 'IN_REVIEW', 'UNRESOLVED_ISSUES']);

const READY_WAIT_MS = Number(process.env.READY_TIMEOUT_MINUTES ?? 10) * 60_000;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const api = createAscClient({ keyId: ASC_KEY_ID, issuer: ASC_ISSUER, p8: ASC_KEY_P8 });

/**
 * Les « Nouveautés » attendues, `[[locale, texte], …]` — le calcul même
 * d'asc-release-notes.mjs (notes cumulées depuis la version en vente). Sans
 * version en vente (une toute première version), Apple n'en accepte pas :
 * rien à contrôler.
 */
async function expectedNotes(appId) {
  const since = await liveVersion(api, appId, PLATFORM);
  if (!since) {
    console.log(`[review] aucune version en vente (${PLATFORM}) : pas de « Nouveautés » à contrôler.`);
    return [];
  }
  const notes = loadNotes({ changelog: CHANGELOG, channel: CHANNEL, version: VERSION, since, format: 'asc' });
  if (!notes || (!notes.fr && !notes.en)) throw new Error(`aucun bloc « ## [${VERSION}] » dans ${CHANGELOG}`);
  console.log(`[review] « Nouveautés » attendues : ${describeNotesVersions(notes.versions)} (en vente : ${since}).`);
  return localePairs(notes);
}

/** La version telle qu'Apple la tient : elle-même, son build, son train TestFlight, ses localisations. */
async function readBack(verId) {
  const ver = (await api('GET', `/v1/appStoreVersions/${verId}`)).data;
  const rel = await api('GET', `/v1/appStoreVersions/${verId}/relationships/build`).catch(() => null);
  const buildId = rel?.data?.id ?? null;
  const b = buildId ? await api('GET', `/v1/builds/${buildId}?include=preReleaseVersion`) : null;
  const preRelease = (b?.included ?? []).find((i) => i.type === 'preReleaseVersions') ?? null;
  const localizations = (await api('GET', `/v1/appStoreVersions/${verId}/appStoreVersionLocalizations?limit=50`)).data ?? [];
  return { ver, build: b?.data ?? null, preRelease, localizations };
}

const main = async () => {
  const app = await findApp(api, BUNDLE_ID);
  const ver = await ensureAppStoreVersion(api, app.id, { version: VERSION, platform: PLATFORM });
  const state = versionState(ver);

  if (state && SUBMITTED_VERSION_STATES.has(state)) {
    console.log(`[review] ${VERSION} (${PLATFORM}) est déjà en « ${state} » — rien à soumettre.`);
    return;
  }
  if (state && !EDITABLE_VERSION_STATES.has(state)) {
    console.error(`::error::${VERSION} (${PLATFORM}) est en « ${state} » — ni éditable ni déjà soumise. Regarde App Store Connect.`);
    process.exit(1);
  }

  // 0) Le build soumis est le DERNIER build TestFlight traité de la version —
  //    celui du run store s'il vient d'être construit, sinon le dernier testé
  //    (« promote »). Le cran test n'ouvre jamais la version App Store : c'est
  //    ici, et ici seulement, qu'un build y est rattaché.
  const tested = await findLatestTestedBuild(api, app.id, { version: VERSION, platform: PLATFORM });
  if (!tested) {
    console.error(`::error::aucun build TestFlight traité pour ${VERSION} (${PLATFORM}) — rien à soumettre.`);
    console.error('Livre d\'abord au cran « test », ou relance au cran « store » sans « reprendre le binaire testé ».');
    process.exit(1);
  }
  const attached = await api('GET', `/v1/appStoreVersions/${ver.id}/relationships/build`).catch(() => null);
  const buildChanged = attached?.data?.id !== tested.id;
  if (!buildChanged) {
    console.log(`[review] build ${tested.attributes.version} déjà rattaché à ${VERSION}.`);
  } else {
    await api('PATCH', `/v1/appStoreVersions/${ver.id}/relationships/build`,
      { data: { type: 'builds', id: tested.id } });
    console.log(`[review] build TestFlight ${tested.attributes.version} rattaché à ${VERSION} (${PLATFORM}) ✓`);
  }

  // 1) Mise en vente automatique à l'approbation.
  await api('PATCH', `/v1/appStoreVersions/${ver.id}`, {
    data: { type: 'appStoreVersions', id: ver.id, attributes: { releaseType: RELEASE_TYPE } },
  });
  console.log(`[review] releaseType = ${RELEASE_TYPE}.`);

  // 1 bis) Les « Nouveautés » de CETTE version : reposées si elles diffèrent
  //    (asc-release-notes.mjs, non bloquant, a pu échouer ; une version
  //    renommée garde celles de son ancien numéro).
  const notes = await expectedNotes(app.id);
  const { localizations } = await readBack(ver.id);
  if (ascNotesProblems(localizations, notes, VERSION).length > 0) {
    await setAppStoreNotes(api, ver.id, notes, (m) => console.log(`[review] ${m}`));
  }

  // 2) Une soumission ouverte, réutilisée ou créée. Pas de filter[state] dans
  //    la requête : le nom du paramètre a changé d'une génération d'API à
  //    l'autre, on trie côté client (même choix que asc-live-version.mjs).
  const open = await api('GET', `/v1/apps/${app.id}/reviewSubmissions?filter[platform]=${PLATFORM}&limit=50`);
  const inFlight = (open.data ?? []).find((s) => IN_FLIGHT_SUBMISSION_STATES.has(s.attributes?.state));
  if (inFlight) {
    // Seulement si c'est LA NÔTRE : une autre version en examen n'est pas un succès.
    const ours = await submissionItemsOf(api, inFlight.id, ver.id);
    if (ours.length === 0) {
      console.error(`::error::une soumission ${PLATFORM} est déjà en « ${inFlight.attributes.state} » pour une AUTRE version que ${VERSION} — rien n'est envoyé. Regarde App Store Connect.`);
      process.exit(1);
    }
    if (inFlight.attributes.state !== 'UNRESOLVED_ISSUES') {
      console.log(`[review] ${VERSION} est déjà en examen (${inFlight.attributes.state}) — rien à envoyer.`);
      return;
    }
    await resolveRefusedItems(api, { items: ours, buildChanged }, (m) => console.log(m));
  }
  let submission = inFlight ?? (open.data ?? []).find((s) => REUSABLE_SUBMISSION_STATES.has(s.attributes?.state));
  if (submission) {
    console.log(`[review] soumission ${submission.id} déjà ouverte (${submission.attributes.state}) — réutilisée.`);
  } else {
    submission = (await api('POST', '/v1/reviewSubmissions', {
      data: {
        type: 'reviewSubmissions',
        attributes: { platform: PLATFORM },
        relationships: { app: { data: { type: 'apps', id: app.id } } },
      },
    })).data;
    console.log(`[review] soumission ${submission.id} ouverte.`);
  }

  // 3) La version dans la soumission (une seule fois).
  if ((await submissionItemsOf(api, submission.id, ver.id)).length > 0) {
    console.log(`[review] la version ${VERSION} est déjà dans la soumission.`);
  } else {
    await api('POST', '/v1/reviewSubmissionItems', {
      data: {
        type: 'reviewSubmissionItems',
        relationships: {
          reviewSubmission: { data: { type: 'reviewSubmissions', id: submission.id } },
          appStoreVersion: { data: { type: 'appStoreVersions', id: ver.id } },
        },
      },
    });
    console.log(`[review] version ${VERSION} ajoutée à la soumission.`);
  }

  // 4) Attendre que la version soit « READY_FOR_REVIEW ». App Store Connect
  //    valide les métadonnées après le rattachement du build, et un envoi
  //    pendant cette validation est refusé.
  const deadline = Date.now() + READY_WAIT_MS;
  for (;;) {
    const now = versionState((await api('GET', `/v1/appStoreVersions/${ver.id}`)).data);
    if (now === 'READY_FOR_REVIEW') break;
    if (now && SUBMITTED_VERSION_STATES.has(now)) {
      console.log(`[review] la version est passée en « ${now} » d'elle-même — rien à envoyer.`);
      return;
    }
    if (Date.now() > deadline) {
      console.error(`::error::la version ${VERSION} est restée en « ${now} » : App Store Connect ne la juge pas prête (métadonnée manquante ?).`);
      process.exit(1);
    }
    console.log(`[review] version en « ${now} » — on attend « READY_FOR_REVIEW »…`);
    await sleep(30_000);
  }

  // 4 bis) Le contrôle, juste avant d'envoyer : version, build, notes, relus chez Apple.
  let seen = await readBack(ver.id);
  if (ascNotesProblems(seen.localizations, notes, VERSION).length > 0) {
    await setAppStoreNotes(api, ver.id, notes, (m) => console.log(`[review] ${m}`));
    seen = await readBack(ver.id);
  }
  const problems = ascSubmissionProblems({ version: VERSION, platform: PLATFORM, expectedBuildId: tested.id, expectedNotes: notes, ...seen });
  if (problems.length > 0) {
    for (const p of problems) console.error(`::error::${p}`);
    console.error(`[review] contrôle avant soumission refusé : ${VERSION} (${PLATFORM}) n'est PAS envoyée.`);
    process.exit(1);
  }
  console.log(`[review] contrôle ✓ — ${VERSION} (${PLATFORM}), build ${tested.attributes.version}, « Nouveautés » ${notes.map(([l]) => l).join(' + ') || '—'}.`);

  // 5) Envoi.
  await api('PATCH', `/v1/reviewSubmissions/${submission.id}`, {
    data: { type: 'reviewSubmissions', id: submission.id, attributes: { submitted: true } },
  });
  console.log(`[review] ${VERSION} (${PLATFORM}) soumise à l'examen ✓ — mise en vente ${RELEASE_TYPE === 'AFTER_APPROVAL' ? 'automatique à l\'approbation' : 'manuelle'}.`);
};

main().catch((e) => {
  console.error(`::error::soumission à l'examen impossible : ${e.message}`);
  console.error("Une version incomplète (captures, classification, conformité chiffrement) est refusée par l'API comme par la console.");
  process.exit(1);
});
