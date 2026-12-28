// Une version refusée se renvoie avec un nouveau build ; jamais avec celui qu'Apple vient de refuser.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { resolveRefusedItems, submissionItemsOf } from '../lib/asc-refused.mjs';

const item = (id, versionId, state) => ({
  id, type: 'reviewSubmissionItems', attributes: { state },
  relationships: { appStoreVersion: { data: { type: 'appStoreVersions', id: versionId } } },
});

function fakeAsc(items) {
  const calls = [];
  const api = async (method, path, body) => {
    calls.push({ method, path, body });
    return method === 'GET' ? { data: items } : {};
  };
  return { api, calls, writes: () => calls.filter((c) => c.method !== 'GET') };
}

const quiet = () => {};

test('les éléments d\'une soumission se lisent avec leur version liée, et ceux des autres versions sont laissés', async () => {
  const { api, calls } = fakeAsc([item('i1', 'v1', 'REJECTED'), item('i2', 'v2', 'REJECTED')]);
  assert.deepEqual((await submissionItemsOf(api, 's1', 'v1')).map((i) => i.id), ['i1']);
  assert.match(calls[0].path, /include=appStoreVersion/);
});

test('un nouveau build : l\'élément refusé est marqué corrigé, les autres ne bougent pas', async () => {
  const { api, writes } = fakeAsc([]);
  await resolveRefusedItems(api, { items: [item('i1', 'v1', 'REJECTED'), item('i3', 'v1', 'READY_FOR_REVIEW')], buildChanged: true }, quiet);
  assert.deepEqual(writes().map((c) => [c.method, c.path, c.body.data.attributes]), [['PATCH', '/v1/reviewSubmissionItems/i1', { resolved: true }]]);
});

test('le même build qu\'au refus : rien n\'est écrit, et le run échoue', async () => {
  const { api, writes } = fakeAsc([]);
  await assert.rejects(resolveRefusedItems(api, { items: [item('i1', 'v1', 'REJECTED')], buildChanged: false }, quiet), /même build/);
  assert.deepEqual(writes(), []);
});

test('un run relancé après la correction : l\'élément est déjà corrigé, le même build passe', async () => {
  const { api, writes } = fakeAsc([]);
  await resolveRefusedItems(api, { items: [item('i1', 'v1', 'READY_FOR_REVIEW')], buildChanged: false }, quiet);
  assert.deepEqual(writes(), []);
});
