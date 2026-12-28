// Soumission Microsoft Store via l'API Store Submission (remplace `msstore
// publish`, qui crée+commit en une passe sans permettre de poser les notes).
// Séquence : token Entra ID → suppression de la soumission pendante éventuelle
// → POST /submissions (clone de la dernière publiée) → mutation MINIMALE du
// clone (notes « Nouveautés » fr-fr/en-us + remplacement du package,
// publication auto conservée) → PUT complet → upload du zip vers le SAS →
// commit → polling jusqu'à acceptation (on n'attend PAS la certification
// complète, ~24-48 h). ÉCHEC FORT (exit 1) : c'est la publication elle-même.
//
// Env requis : PARTNER_TENANT_ID, PARTNER_CLIENT_ID, PARTNER_CLIENT_SECRET,
//   STORE_ID (applicationId, ex. 9NKHL0T84245), PACKAGE_ZIP (chemin du zip),
//   PACKAGE_FILE_NAME (nom du .msix DANS le zip), VERSION (x.y.z).
// Env optionnels : CHANNEL (défaut win), CHANGELOG (défaut CHANGELOG.md),
//   SUBMIT_TIMEOUT_MINUTES (30), POLL_SECONDS (30),
//   FLIGHT_ID — soumet au VOL de paquet de cet ID (groupe de testeurs) au lieu
//   de la fiche publique : mêmes étapes sous `/flights/<id>`, sans notes (un
//   vol n'a pas de fiche). Voir lib/msstore-submission.mjs.
//   NOTES_SINCE_BLOCK — le bloc de updates/store-versions.json qui dit ce que
//   la fiche sert déjà (« win » pour le bureau) : les notes reprennent alors
//   les versions sautées (lib/changelog.mjs → notesVersions).
//   NOTES_SINCE_TAG — la même chose pour une app hors de ce manifeste : le début
//   de ses tags de livraison (« server-windows-v »). Tentacle Server pour
//   Windows ne suit pas chaque serveur (la 1.60.0 n'y est jamais sortie).
//   Aucun des deux : la seule version.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import { describeNotesVersions, loadNotes } from './lib/changelog.mjs';
import { manifestVersion } from './lib/published.mjs';
import { prepareSubmission, submissionTarget } from './lib/msstore-submission.mjs';
import { shippedBefore } from './lib/versions.mjs';

const {
  PARTNER_TENANT_ID, PARTNER_CLIENT_ID, PARTNER_CLIENT_SECRET,
  STORE_ID, PACKAGE_ZIP, PACKAGE_FILE_NAME, VERSION,
  CHANNEL = 'win', CHANGELOG = 'CHANGELOG.md', FLIGHT_ID = '', NOTES_SINCE_BLOCK = '',
  NOTES_SINCE_TAG = '',
} = process.env;
const TARGET = submissionTarget({ flightId: FLIGHT_ID.trim() });
const TIMEOUT_MS = Number(process.env.SUBMIT_TIMEOUT_MINUTES ?? 30) * 60_000;
const POLL_MS = Number(process.env.POLL_SECONDS ?? 30) * 1000;

const FAILED_STATUSES = new Set([
  'CommitFailed', 'PreProcessingFailed', 'CertificationFailed', 'PublishFailed', 'ReleaseFailed', 'Canceled',
]);
// Soumission ACCEPTÉE par le Store (la certification/publication suit toute seule).
const ACCEPTED_STATUSES = new Set([
  'Certification', 'PendingPublication', 'Publishing', 'Published', 'Release',
]);

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function fail(msg) { console.error(`[msstore] ${msg}`); process.exit(1); }

/** Ce que la fiche sert déjà, d'après le manifeste ou les tags de livraison ; `null` : on ne sait pas. */
function alreadyServed() {
  if (NOTES_SINCE_BLOCK) return manifestVersion(NOTES_SINCE_BLOCK);
  if (!NOTES_SINCE_TAG) return null;
  try {
    const refs = execFileSync('git', ['ls-remote', '--tags', 'origin', `${NOTES_SINCE_TAG}*`], { encoding: 'utf8' });
    return shippedBefore(refs, { prefix: NOTES_SINCE_TAG, version: VERSION });
  } catch {
    // Des notes plus courtes ne valent pas une livraison arrêtée.
    console.warn('[msstore] tags de livraison illisibles : les notes de la seule version.');
    return null;
  }
}

async function main() {
  for (const [k, v] of Object.entries({ PARTNER_TENANT_ID, PARTNER_CLIENT_ID, PARTNER_CLIENT_SECRET, STORE_ID, PACKAGE_ZIP, PACKAGE_FILE_NAME })) {
    if (!v) fail(`variable ${k} manquante`);
  }

  // 1) Token Entra ID (client credentials, resource devcenter).
  const tokRes = await fetch(`https://login.microsoftonline.com/${PARTNER_TENANT_ID}/oauth2/token`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
    body: new URLSearchParams({
      grant_type: 'client_credentials',
      client_id: PARTNER_CLIENT_ID,
      client_secret: PARTNER_CLIENT_SECRET,
      resource: 'https://manage.devcenter.microsoft.com',
    }),
  });
  const tok = await tokRes.json().catch(() => ({}));
  if (!tokRes.ok || !tok.access_token) fail(`token Entra ID refusé (${tokRes.status}): ${JSON.stringify(tok)}`);

  const BASE = `https://manage.devcenter.microsoft.com/v1.0/my/applications/${STORE_ID}`;
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  // Retry sur 5xx / 429 / erreur réseau : l'API de soumission Store est
  // régulièrement dégradée (504 Gateway Timeout par vagues) — sans ça, un
  // hoquet côté Microsoft faisait échouer toute la release.
  const api = async (method, path = '', body) => {
    const MAX = 6;
    let lastErr;
    for (let attempt = 1; attempt <= MAX; attempt++) {
      let r;
      try {
        r = await fetch(BASE + path, {
          method,
          headers: { Authorization: `Bearer ${tok.access_token}`, 'Content-Type': 'application/json' },
          body: body ? JSON.stringify(body) : undefined,
        });
      } catch (e) {
        lastErr = new Error(`${method} ${path || '/'} → réseau: ${e.message}`);
        if (attempt < MAX) { const w = Math.min(30000, 2000 * 2 ** (attempt - 1)); console.log(`[msstore] ${lastErr.message} — retry ${attempt}/${MAX - 1} dans ${w / 1000}s`); await sleep(w); continue; }
        throw lastErr;
      }
      const j = r.status === 204 ? {} : await r.json().catch(() => ({}));
      if (r.ok) return j;
      // Transitoire (429 / 5xx) → on retente ; sinon échec immédiat.
      if ((r.status === 429 || r.status >= 500) && attempt < MAX) {
        const w = Math.min(30000, 2000 * 2 ** (attempt - 1));
        console.log(`[msstore] ${method} ${path || '/'} → ${r.status} — retry ${attempt}/${MAX - 1} dans ${w / 1000}s`);
        await sleep(w);
        continue;
      }
      throw new Error(`${method} ${path || '/'} → ${r.status} ${JSON.stringify(j)}`);
    }
    throw lastErr;
  };

  // 2) Soumission pendante ? On la supprime (même comportement que le CLI).
  //    Si elle est déjà en certification, le DELETE échoue → on s'arrête au
  //    lieu d'annuler une certification en cours à l'aveugle.
  const P = TARGET.path; // '' pour la fiche publique, '/flights/<id>' pour un vol
  console.log(`[msstore] cible : ${TARGET.label}.`);
  const app = await api('GET', P);
  const pending = app[TARGET.pendingKey];
  if (pending?.id) {
    console.log(`[msstore] soumission pendante ${pending.id} — suppression…`);
    try {
      await api('DELETE', `${P}/submissions/${pending.id}`);
    } catch (e) {
      fail(`suppression de la soumission pendante impossible (probablement en certification — à gérer dans le Partner Center) : ${e.message}`);
    }
  }

  // 3) Nouvelle soumission = clone de la dernière publiée (listings inclus).
  const sub = await api('POST', `${P}/submissions`);
  console.log(`[msstore] soumission ${sub.id} créée (clone de la publiée).`);

  // 4) Mutation minimale du clone (PUT remplace l'objet ENTIER → on renvoie le
  //    clone intégral, mutations comprises : trailers/pricing préservés).
  const since = alreadyServed();
  const notes = TARGET.notes
    ? loadNotes({ changelog: CHANGELOG, channel: CHANNEL, version: VERSION, since, format: 'msstore' })
    : null;
  if (notes) console.log(`[msstore] fiche à ${since ?? '?'} — notes de ${describeNotesVersions(notes.versions)}.`);
  for (const line of prepareSubmission(sub, TARGET, { notes, packageFileName: PACKAGE_FILE_NAME })) {
    (line.level === 'warn' ? console.warn : console.log)(`[msstore] ${line.text}`);
  }

  await api('PUT', `${P}/submissions/${sub.id}`, sub);
  console.log('[msstore] soumission mise à jour (package + notes).');

  // 5) Upload du zip vers Azure Blob (SAS). Gotcha documenté : les « + » du SAS
  //    doivent être ré-encodés sinon 403 AuthenticationFailed.
  const uploadUrl = sub.fileUploadUrl.replace(/\+/g, '%2B');
  const zip = fs.readFileSync(PACKAGE_ZIP);
  const up = await fetch(uploadUrl, {
    method: 'PUT',
    headers: { 'x-ms-blob-type': 'BlockBlob', 'Content-Length': String(zip.length) },
    body: zip,
  });
  if (up.status !== 201) fail(`upload du package échoué (${up.status}): ${await up.text().catch(() => '')}`);
  console.log(`[msstore] package uploadé (${(zip.length / 1024 / 1024).toFixed(1)} Mo).`);

  // 6) Commit + polling du statut.
  await api('POST', `${P}/submissions/${sub.id}/commit`);
  console.log('[msstore] commit lancé — polling du statut…');

  const deadline = Date.now() + TIMEOUT_MS;
  for (;;) {
    await sleep(POLL_MS);
    const st = await api('GET', `${P}/submissions/${sub.id}/status`);
    const status = st.status ?? 'inconnu';
    if (ACCEPTED_STATUSES.has(status)) {
      console.log(`[msstore] soumission acceptée (statut : ${status}) — certification/publication automatiques côté Store. ✓`);
      return;
    }
    if (FAILED_STATUSES.has(status)) {
      console.error(`[msstore] échec (statut : ${status})`);
      for (const err of st.statusDetails?.errors ?? []) console.error(`  - ${err.code}: ${err.details}`);
      for (const w of st.statusDetails?.warnings ?? []) console.error(`  ⚠ ${w.code}: ${w.details}`);
      process.exit(1);
    }
    if (Date.now() > deadline) {
      fail(`timeout — statut « ${status} » ; la soumission ${sub.id} reste consultable dans le Partner Center.`);
    }
    console.log(`[msstore] statut : ${status}…`);
  }
}

main().catch((e) => fail(e.message));
