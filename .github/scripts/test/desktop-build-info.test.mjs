// La connexion directe à Jellyfin du bureau (H-11) : l'entrée, le fichier des paquets, et la reprise
// d'un binaire testé, refusée dès que sa valeur n'est pas celle demandée.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  buildInfoArtifactName, parseBuildInfo, parseJellyfinDirectInput, promoteDirectVerdict,
} from '../lib/desktop-build-info.mjs';

test("l'entrée : éteinte d'office, vide compris (un tag, une page qui ne l'envoie pas)", () => {
  assert.equal(parseJellyfinDirectInput(''), false);
  assert.equal(parseJellyfinDirectInput(undefined), false);
  assert.equal(parseJellyfinDirectInput('false'), false);
  assert.equal(parseJellyfinDirectInput('true'), true);
  assert.equal(parseJellyfinDirectInput('TRUE'), true);
  // Une faute de frappe n'allume rien en silence.
  assert.throws(() => parseJellyfinDirectInput('oui'), /jellyfin_direct/);
});

test('le fichier des paquets se lit, ou rend null', () => {
  assert.deepEqual(
    parseBuildInfo('{"schema":1,"jellyfinDirect":false,"version":"1.50.0","verified":true}'),
    { jellyfinDirect: false, version: '1.50.0', verified: true },
  );
  assert.equal(parseBuildInfo('{"schema":1,"jellyfinDirect":true,"version":"1.50.0","verified":false}').verified, false);
  assert.equal(parseBuildInfo(''), null);
  assert.equal(parseBuildInfo('pas du json'), null);
  assert.equal(parseBuildInfo('{"schema":2,"jellyfinDirect":false}'), null);
  assert.equal(parseBuildInfo('{"schema":1,"jellyfinDirect":"false"}'), null);
  assert.equal(parseBuildInfo('null'), null);
});

test("l'artefact macOS est nommé par la version ET le build", () => {
  assert.equal(buildInfoArtifactName('macos', '1.50.0', '1520000'), 'desktop-build-info-macos-1.50.0-1520000');
});

const base = { label: 'macOS', version: '1.50.0', source: 'artefact du build 1520000' };
const info = (jellyfinDirect, version = '1.50.0') => ({ jellyfinDirect, version, verified: true });

test('une reprise à la même valeur passe', () => {
  assert.equal(promoteDirectVerdict({ ...base, wanted: false, recorded: info(false) }).ok, true);
  assert.equal(promoteDirectVerdict({ ...base, wanted: true, recorded: info(true) }).ok, true);
});

test('une reprise à une AUTRE valeur est refusée, et le message dit quoi faire', () => {
  const allumee = promoteDirectVerdict({ ...base, wanted: false, recorded: info(true) });
  assert.equal(allumee.ok, false);
  assert.match(allumee.reason, /ALLUMÉE, la livraison la demande ÉTEINTE/);
  assert.match(allumee.reason, /SANS « reprendre ce qui a été testé »/);
  const eteinte = promoteDirectVerdict({ ...base, wanted: true, recorded: info(false) });
  assert.equal(eteinte.ok, false);
  assert.match(eteinte.reason, /ÉTEINTE, la livraison la demande ALLUMÉE/);
});

test('un binaire testé muet (aucun fichier, artefact expiré) ou d\'une autre version est refusé', () => {
  const muet = promoteDirectVerdict({ ...base, wanted: false, recorded: null });
  assert.equal(muet.ok, false);
  assert.match(muet.reason, /ne dit pas/);
  const autre = promoteDirectVerdict({ ...base, wanted: false, recorded: info(false, '1.49.9') });
  assert.equal(autre.ok, false);
  assert.match(autre.reason, /1\.49\.9/);
});
