import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdtemp, realpath, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';
import { ChatSession } from '../src/chatSession.js';
import { IdentityClient } from '../src/identityClient.js';
import { parseCommand } from '../src/memoryProjection.js';
import { reconfirmation } from '../src/reconfirmation.js';

test('reconfirmation gives a neutral template without reflecting any supplied key', () => {
  for (const kind of ['fact', 'preference']) {
    const notice = reconfirmation(kind, 'lamp-glaze');
    assert.match(notice, /^No current (fact|preference) for that key\./);
    assert.match(notice, /For a new slot/);
    assert.equal(notice, reconfirmation(kind, 't' + '7'.repeat(31)));
    assert.doesNotMatch(notice, /lamp-glaze|t7|https?:|before|again|withdraw|eras/i);
    const command = fillTemplate(notice, 'lamp-glaze', 'Bright clay');
    assert.deepEqual(parseCommand(command), { action: 'remember', kind, key: 'lamp-glaze', value: 'Bright clay' });
  }
});

test('reconfirmation holds on unsupported kinds and malformed keys', () => {
  for (const kind of ['relationship', 'work', 'commitment', 'open', 'FACT', null, {}, 'fact\n']) {
    assert.equal(reconfirmation(kind, 'lamp-glaze'), null);
  }
  for (const key of [
    '', 'a'.repeat(33), '1lamp', 'Lamp', 'a_b', 'a b', 'b\n', 'a\u200f', 'a\u2028',
    'thing = new value', 'http://example.invalid', 't\u00e9', ' lamp', null, 42, ['lamp'],
    { toString() { throw Error('A key object must never be coerced'); } },
  ]) assert.equal(reconfirmation('fact', key), null);
});

function fillTemplate(notice, key, value) {
  const template = /“([^”]+)”/.exec(notice)?.[1];
  assert.ok(template);
  return template.replace('<key>', key).replace('<value>', value);
}

const binary = process.env.PNEUMA_VERIFIED_BRIDGE;

async function withSession(args, run) {
  const child = spawn(binary, args, { windowsHide: true, stdio: ['ignore', 'ignore', 'pipe'] });
  const lines = createInterface({ input: child.stderr });
  try {
    const [line] = await Promise.race([
      once(lines, 'line', { signal: AbortSignal.timeout(15000) }),
      once(child, 'exit').then(() => assert.fail('Bridge stopped before listening')),
    ]);
    assert.match(line, /^bridge listening at http:\/\/127\.0\.0\.1:\d+$/);
    const url = line.split(' ').at(-1);
    const chat = new ChatSession(url);
    const identity = new IdentityClient(url);
    const read = () => chat.read('reconfirmation-trial', identity);
    await run(read, async prompt => chat.command(await read(), prompt, false));
  } finally {
    lines.close();
    if (child.pid && child.exitCode === null && child.signalCode === null) {
      const closed = once(child, 'exit');
      child.kill();
      await closed;
    }
  }
}

test('a real session accepts a fresh explicit declaration and keeps withdrawn and erased slots silent',
  { skip: !binary, timeout: 45000 }, async t => {
    const root = await mkdtemp(join(await realpath(tmpdir()), 'reconfirmation-test-'));
    t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));
    const args = ['--vault', join(root, 'vault'), '--keys', join(root, 'keys')];
    const notice = reconfirmation('fact', 'lamp-glaze');
    const fresh = fillTemplate(notice, 'lamp-glaze', 'River clay');
    let erasedRecord;
    await withSession(args, async (read, command) => {
      assert.deepEqual((await command('recall fact lamp-glaze')).contextUsed, []);
      assert.equal((await read()).next_turn, 'turn-1');
      assert.deepEqual((await read()).anchors, []);
      assert.equal((await command(fresh)).reply, 'Saved.');
      const saved = await command('recall fact lamp-glaze');
      assert.equal(saved.reply, 'fact lamp-glaze = River clay');
      assert.ok(saved.contextUsed[0]?.sourceId);
      await command('withdraw fact lamp-glaze');
      await assert.rejects(command(fresh), /Session change refused/);
      const withdrawn = await command('recall fact lamp-glaze');
      assert.deepEqual(withdrawn.contextUsed, []);
      assert.doesNotMatch(withdrawn.reply, /River clay/i);

      await command('remember fact cup-glaze = Ash slip');
      await command('correct fact cup-glaze = Moss wash');
      erasedRecord = (await command('recall fact cup-glaze')).contextUsed[0].id;
      assert.match(erasedRecord, /^sha256:[0-9a-f]{64}$/);
    });
    execFileSync(binary, [...args, '--erase-payload', erasedRecord], { windowsHide: true, timeout: 15000 });
    await withSession(args, async (read, command) => {
      const erased = await command('recall fact cup-glaze');
      assert.deepEqual(erased.contextUsed, []);
      assert.doesNotMatch(erased.reply, /Ash slip|Moss wash/i);
      assert.equal(notice, reconfirmation('fact', 'cup-glaze'));
      await assert.rejects(command(fillTemplate(notice, 'cup-glaze', 'Fresh blue')), /Session change refused/);
      assert.deepEqual((await read()).anchors, []);
      assert.equal((await read()).next_turn, 'turn-1');
    });
  });
