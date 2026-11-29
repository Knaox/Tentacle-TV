// Le flux de mise à jour du bureau Rust : un niveau douteux, un plancher qui bloquerait
// tout le monde, un flux qui recule, une archive manquante — REFUSÉS, jamais publiés.
import assert from 'node:assert/strict';
import { generateKeyPairSync } from 'node:crypto';
import { test } from 'node:test';
import {
  deliveryManifest, feedOnlyManifest, levelOfManifest, reviewProblems, storeServingManifest,
} from '../lib/desktop-feed.mjs';
import { openEnvelope, publicKeyOf, signEnvelope } from '../lib/desktop-feed-sign.mjs';

const SHA = 'a'.repeat(64);
const asset = (name) => ({ url: `https://example.org/${name}`, sha256: SHA, size: 1000 });
const REASON = { fr: 'Corrige une faille.', en: 'Fixes a vulnerability.' };

const delivery = (over = {}) => ({
  version: '1.51.0', channel: 'stable', level: 'normal', mandatoryBelow: '', previous: null,
  targets: ['macos-arm64', 'linux-x86_64-appimage'],
  assets: { 'macos-arm64': asset('a.tar.xz'), 'linux-x86_64-appimage': asset('a.AppImage') },
  notes: { fr: '• Nouveau', en: '• New' }, now: 2000, ...over,
});
const served = (over = {}) => ({ ...deliveryManifest(delivery({ version: '1.50.0', now: 1000 })).manifest, ...over });

test('une livraison normale : le manifeste que l\'app lit, sans plancher ni raison', () => {
  const { problems, manifest } = deliveryManifest(delivery());
  assert.deepEqual(problems, []);
  assert.equal(manifest.severity, 'minor');
  assert.equal(manifest.issuedAt, 2000);
  assert.equal('minVersion' in manifest || 'reason' in manifest || 'majorSince' in manifest, false);
  assert.deepEqual(Object.keys(manifest.assets), ['linux-x86_64-appimage', 'macos-arm64']);
});

test('un niveau absent ou inconnu fait refuser — le défaut de l\'ENTRÉE est « normal », pas celui de la règle', () => {
  for (const level of [undefined, '', 'Normal', 'critical', 'urgent', 'minor']) {
    const { problems, manifest } = deliveryManifest(delivery({ level }));
    assert.equal(manifest, null, String(level));
    assert.match(problems.join('\n'), /niveau .* absent ou inconnu/);
  }
});

test('les trois niveaux écrivent les mots que l\'app lit', () => {
  assert.equal(deliveryManifest(delivery({ level: 'important' })).manifest.severity, 'major');
  const mandatory = deliveryManifest(delivery({ level: 'mandatory', reason: REASON })).manifest;
  assert.equal(mandatory.severity, 'critical');
  assert.deepEqual(mandatory.reason, REASON);
  assert.equal(levelOfManifest(mandatory), 'mandatory');
  assert.equal(levelOfManifest({ severity: 'inconnu' }), 'normal');
});

test('une obligatoire sans sa raison dans les deux langues est refusée', () => {
  for (const reason of [undefined, { fr: 'Faille.', en: '' }, { fr: ' ', en: 'Fix.' }]) {
    assert.match(deliveryManifest(delivery({ level: 'mandatory', reason })).problems.join('\n'), /sans sa raison/);
  }
  // Un plancher relevé rend obligatoire lui aussi : même exigence.
  assert.match(deliveryManifest(delivery({ mandatoryBelow: '1.50.0' })).problems.join('\n'), /sans sa raison/);
});

test('le plancher : au-dessus de la version, mal formé, ou qui baisse sans demande → refus', () => {
  const problems = (over) => deliveryManifest(delivery({ reason: REASON, ...over })).problems.join('\n');
  assert.match(problems({ mandatoryBelow: '1.52.0' }), /au-dessus de la version livrée/);
  assert.match(problems({ mandatoryBelow: '1.5' }), /pas une version/);
  const previous = served({ minVersion: '1.49.0' });
  assert.match(problems({ previous, mandatoryBelow: '1.48.0' }), /plus bas que celui en service/);
  assert.equal(problems({ previous, mandatoryBelow: '1.48.0', allowLowerFloor: true }), '');
  // Vide : le plancher en service est GARDÉ, sans raison exigée (rien ne change pour personne).
  const kept = deliveryManifest(delivery({ previous }));
  assert.deepEqual(kept.problems, []);
  assert.equal(kept.manifest.minVersion, '1.49.0');
  // Relevé jusqu'à la version livrée : permis.
  assert.equal(deliveryManifest(delivery({ previous, mandatoryBelow: '1.51.0', reason: REASON })).manifest.minVersion, '1.51.0');
});

test('un flux qui recule (date ou version) ou change de canal est refusé', () => {
  const previous = served({ issuedAt: 2000 });
  assert.match(deliveryManifest(delivery({ previous })).problems.join('\n'), /issuedAt 2000 ne dépasse pas/);
  assert.match(deliveryManifest(delivery({ previous, now: 1999 })).problems.join('\n'), /issuedAt/);
  assert.match(deliveryManifest(delivery({ previous: served({ version: '1.52.0' }) })).problems.join('\n'), /sert déjà 1\.52\.0/);
  assert.match(deliveryManifest(delivery({ previous: served({ channel: 'beta' }) })).problems.join('\n'), /canal « beta »/);
  assert.match(deliveryManifest(delivery({ now: undefined })).problems.join('\n'), /date d'émission absente/);
});

test('une archive manquante ou mal formée pour une cible livrée est refusée', () => {
  const problems = (over) => deliveryManifest(delivery(over)).problems.join('\n');
  assert.match(problems({ targets: ['macos-arm64', 'macos-x86_64'] }), /archive manquante pour la cible livrée « macos-x86_64 »/);
  assert.match(problems({ targets: [] }), /aucune cible livrée/);
  const broken = (asset_) => problems({ assets: { 'macos-arm64': asset_, 'linux-x86_64-appimage': asset('x') } });
  assert.match(broken({ ...asset('a'), url: 'http://example.org/a' }), /adresse non https/);
  assert.match(broken({ ...asset('a'), sha256: 'abc' }), /empreinte/);
  assert.match(broken({ ...asset('a'), size: 0 }), /taille absente/);
  assert.match(problems({ assets: { ...delivery().assets, 'amiga-68k': asset('x') } }), /clé inconnue de l'app/);
});

test('une normale après une importante garde « majorSince » ; une importante le pose', () => {
  const important = deliveryManifest(delivery({ level: 'important' })).manifest;
  assert.equal(important.majorSince, '1.51.0');
  const next = deliveryManifest(delivery({ version: '1.51.1', previous: important, now: 3000 })).manifest;
  assert.equal(next.majorSince, '1.51.0');
  assert.equal(next.severity, 'minor');
});

test('flux seul : relever le niveau ou le plancher d\'une version déjà livrée, sans rien reconstruire', () => {
  const previous = served();
  const { problems, manifest } = feedOnlyManifest({ previous, level: 'mandatory', reason: REASON, now: 5000 });
  assert.deepEqual(problems, []);
  assert.equal(manifest.version, '1.50.0');
  assert.equal(manifest.severity, 'critical');
  assert.deepEqual(manifest.assets, previous.assets);
  assert.deepEqual(manifest.reason, REASON);
  assert.equal(manifest.issuedAt, 5000);
  const floor = feedOnlyManifest({ previous, level: 'normal', mandatoryBelow: '1.50.0', reason: REASON, now: 5000 });
  assert.equal(floor.manifest.minVersion, '1.50.0');
  // Refus : rien en service, sans raison, date qui recule, plancher au-dessus, niveau qui baisse.
  const refused = (over) => feedOnlyManifest({ previous, level: 'mandatory', reason: REASON, now: 5000, ...over }).problems.join('\n');
  assert.match(refused({ previous: null }), /aucun flux en service/);
  assert.match(refused({ reason: undefined }), /sans sa raison/);
  assert.match(refused({ now: 1000 }), /issuedAt/);
  assert.match(refused({ mandatoryBelow: '1.50.1' }), /au-dessus de la version/);
  assert.match(refused({ level: 'urgent' }), /absent ou inconnu/);
  assert.match(refused({ previous: manifest, level: 'normal', now: 6000 }), /plus bas que celui en service/);
  assert.equal(refused({ previous: manifest, level: 'normal', now: 6000, allowLowerLevel: true }), '');
});

test('une boutique n\'entre au flux que lorsqu\'elle sert la version, et ne recule jamais', () => {
  const previous = served();
  const url = 'https://apps.apple.com/app/id1';
  const live = storeServingManifest({ previous, store: 'mac-app-store', version: '1.50.0', url, now: 1500 });
  assert.deepEqual(live.problems, []);
  assert.deepEqual(live.manifest.stores, { 'mac-app-store': { version: '1.50.0', url } });
  assert.equal(live.manifest.issuedAt, 1500);
  const refused = (over) => storeServingManifest({ previous: live.manifest, store: 'mac-app-store', version: '1.50.0', url, now: 1600, ...over }).problems.join('\n');
  assert.match(refused({ version: '1.49.0' }), /recul/);
  assert.match(refused({ version: '1.51.0' }), /plus récente que le flux/);
  assert.match(refused({ store: 'autre' }), /inconnue de l'app/);
  assert.match(refused({ url: 'file:///x' }), /adresse de la fiche/);
  assert.match(refused({ now: 1500 }), /issuedAt/);
  // Une livraison suivante GARDE ce que la boutique sert (elle n'y est pas encore).
  const next = deliveryManifest(delivery({ previous: live.manifest, now: 3000 })).manifest;
  assert.deepEqual(next.stores, live.manifest.stores);
});

test('le flux signé se relit par sa clé, et une retouche ou une autre clé est refusée', () => {
  const { privateKey } = generateKeyPairSync('ed25519');
  const pem = privateKey.export({ type: 'pkcs8', format: 'pem' });
  const { manifest } = deliveryManifest(delivery());
  const envelope = signEnvelope(manifest, pem, 'tentacle-test');
  const keys = { 'tentacle-test': publicKeyOf(pem) };
  assert.deepEqual(openEnvelope(envelope, keys), { ok: true, keyId: 'tentacle-test', manifest });
  const tampered = JSON.parse(envelope);
  tampered.manifest = tampered.manifest.replace('1.51.0', '9.9.9');
  assert.deepEqual(openEnvelope(JSON.stringify(tampered), keys), { ok: false, code: 'bad_signature' });
  const other = generateKeyPairSync('ed25519').privateKey.export({ type: 'pkcs8', format: 'pem' });
  assert.equal(openEnvelope(envelope, { 'tentacle-test': publicKeyOf(other) }).code, 'bad_signature');
  assert.equal(openEnvelope(envelope, {}).code, 'unknown_key');
  assert.equal(openEnvelope('pas du json', keys).code, 'envelope_unreadable');
});

test('avant publication : ce que l\'app relit et ce qui est en ligne doivent être la décision', () => {
  const { manifest: decided } = deliveryManifest(delivery({ level: 'mandatory', reason: REASON, mandatoryBelow: '1.50.0' }));
  const readBack = {
    ok: true,
    manifest: {
      version: '1.51.0', channel: 'stable', level: 'mandatory', minVersion: '1.50.0', issuedAt: 2000,
      reason: REASON, assets: decided.assets, stores: {},
    },
  };
  const downloads = { 'macos-arm64': { sha256: SHA, size: 1000 }, 'linux-x86_64-appimage': { sha256: SHA, size: 1000 } };
  assert.deepEqual(reviewProblems({ decided, readBack, downloads }), []);
  const problems = (change) => {
    const copy = structuredClone({ readBack, downloads });
    change(copy);
    return reviewProblems({ decided, ...copy }).join('\n');
  };
  assert.match(problems((c) => { c.readBack = { ok: false, code: 'bad_signature' }; }), /refuse le flux signé : bad_signature/);
  assert.match(problems((c) => { c.readBack.manifest.level = 'normal'; }), /niveau : l'app lit « normal »/);
  assert.match(problems((c) => { c.readBack.manifest.minVersion = undefined; }), /plancher/);
  assert.match(problems((c) => { c.readBack.manifest.issuedAt = 1; }), /issuedAt/);
  assert.match(problems((c) => { delete c.readBack.manifest.assets['macos-arm64']; }), /archives/);
  assert.match(problems((c) => { c.readBack.manifest.assets['macos-arm64'].sha256 = 'b'.repeat(64); }), /ne lit pas ce qui a été décidé/);
  assert.match(problems((c) => { delete c.downloads['macos-arm64']; }), /pas retéléchargée/);
  assert.match(problems((c) => { c.downloads['macos-arm64'].sha256 = 'b'.repeat(64); }), /n'a pas l'empreinte signée/);
  assert.match(problems((c) => { c.readBack.manifest.reason = { fr: 'Autre', en: REASON.en }; }), /raison \(fr\)/);
});
