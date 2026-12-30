// Synthetic edits cross the same HTTP boundary as the profile editor.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';

test('chat refuses a missing vault identity and rereads its fields after edits', async t => {
  let profile = null;
  const calls = [];
  const provider = new MockProvider({ id: 'mock', label: 'Test' });
  const complete = provider.complete.bind(provider);
  provider.complete = async (id, input) => {
    calls.push(input);
    return complete(id, input);
  };
  const server = createServer({ providers: [provider], identityClient: {
    async get() {
      if (!profile) throw new Error('withdrawn');
      return profile;
    },
    async set(value) { profile = value; return value; },
  } });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(() => server.close());
  const post = (path, body) => fetch('http://127.0.0.1:' + server.address().port + '/api/' + path, {
    method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body),
  });
  const chat = () => post('chat', {
    session_id: 'synthetic', model: 'mock', prompt: 'Hello', identity: 'client replacement',
  });
  assert.equal((await chat()).status, 503);
  assert.equal(calls.length, 0);
  assert.equal((await post('identity', {
    name: 'Workshop', purpose: 'Planning', personality: 'Brief', values: ['Accuracy'],
    operating_principles: ['State uncertainty'], sponsor: 'not accepted', writer: 'untrusted',
  })).status, 200);
  assert.equal(profile.sponsor, undefined);
  assert.equal(profile.writer, undefined);
  assert.equal((await chat()).status, 200);
  assert.match(calls[0].identity, /Workshop/);
  assert.doesNotMatch(calls[0].identity, /client replacement/);
  assert.ok(calls[0].rules.includes('State uncertainty'));
  assert.ok(calls[0].rules.includes('Values: Accuracy'));
  profile = null;
  assert.equal((await chat()).status, 503);
  assert.equal(calls.length, 1);
});
