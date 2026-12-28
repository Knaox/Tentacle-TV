import assert from 'node:assert/strict';
import { test } from 'node:test';
import { shippedBefore } from '../lib/versions.mjs';

const refs = ['1.0.0', '1.52.0', '1.9.0', '1.61.0'].map((v) => `abc123\trefs/tags/server-windows-v${v}`)
  .concat('abc123\trefs/tags/server-windows-v1.52.0^{}', 'abc123\trefs/tags/server-v1.60.0', 'abc123\trefs/tags/server-windows-vtest', '')
  .join('\n');
const before = (version, from = refs) => shippedBefore(from, { prefix: 'server-windows-v', version });

test('la dernière version livrée, dans l’ordre des versions et non des lettres', () => {
  assert.equal(before('1.61.0'), '1.52.0');
  assert.equal(before('1.62.0'), '1.61.0');
});

test('jamais livrée, ou rien en dessous : on ne sait pas', () => {
  assert.equal(before('1.0.0'), null);
  assert.equal(before('1.61.0', ''), null);
});
