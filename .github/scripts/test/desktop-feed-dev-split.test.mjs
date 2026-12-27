// Linux et TestFlight publiés CHACUN À SON HEURE (27/12) : à un même build, le premier arrivé pose le
// flux, le second le complète. Le résultat est celui d'une publication commune, dans les deux ordres.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { devAssetUrl, devFeedManifest } from '../lib/desktop-feed-dev.mjs';

const KEY = 'linux-x86_64-appimage';
const linux = (build) => ({ [KEY]: { url: devAssetUrl('Knaox/Tentacle-TV', `Tentacle_TV-1.60.1-b${build}-x86_64.AppImage`), sha256: 'a'.repeat(64), size: 9 } });
const run = (over) => devFeedManifest({ previous: null, version: '1.60.1', build: 200, assets: null, testflight: false, notes: { fr: 'dev', en: 'dev' }, now: 5000, ...over });
const ok = ({ problems, manifest }) => { assert.deepEqual(problems, []); return manifest; };
// Le flux d'avant : les deux systèmes au build 100.
const served = (mandatory) => ok(run({ build: 100, assets: linux(100), testflight: true, mandatory, now: 1000 }));

for (const [before, mandatory] of [[false, false], [false, true], [true, false]]) {
  const label = `${before ? 'plancher en service, ' : ''}build ${mandatory ? 'obligatoire' : 'normal'}`;
  const previous = served(before);
  const together = ok(run({ previous, assets: linux(200), testflight: true, mandatory }));

  test(`Linux d'abord, TestFlight ensuite : le même flux qu'ensemble (${label})`, () => {
    const first = ok(run({ previous, assets: linux(200), mandatory, now: 3000 }));
    assert.equal(first.build, 200, 'Linux est servi sans attendre');
    assert.equal(first.stores.testflight.build, 100, 'TestFlight sert encore le build d\'avant');
    assert.deepEqual(ok(run({ previous: first, testflight: true, mandatory })), together);
  });

  test(`TestFlight d'abord, Linux ensuite : le même flux qu'ensemble (${label})`, () => {
    const first = ok(run({ previous, testflight: true, mandatory, now: 3000 }));
    assert.deepEqual([first.build, first.stores.testflight.build], [100, 200]);
    assert.deepEqual(ok(run({ previous: first, assets: linux(200), mandatory })), together);
  });
}

test('desktop.yml : Linux n\'attend pas macOS, et les deux publications partagent une file', () => {
  const yml = readFileSync(new URL('../../workflows/desktop.yml', import.meta.url), 'utf8');
  const job = (name) => yml.split(`\n  ${name}:\n`)[1].split(/\n {2}\S/)[0];
  assert.match(job('dev-feed-linux'), /needs: \[prepare, linux, quality-gate\]/);
  assert.match(job('dev-feed-testflight'), /needs: \[prepare, mac-attach, quality-gate\]/);
  for (const name of ['dev-feed-linux', 'dev-feed-testflight']) {
    assert.match(job(name), /group: desktop-feed-dev\n\s+cancel-in-progress: false/);
  }
});
