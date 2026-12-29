import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';
import { CaptureClient } from '../src/captureClient.js';
import { RecallClient } from '../src/recallClient.js';
import { MockProvider } from '../src/providers/mock.js';
import { createServer } from '../src/server.js';

const quote = 'Amber panels travel through the southern gate after every second quiet bell';
const prompt = 'Beacon';
const provider = () => new MockProvider({ responses: [{ text: quote }] });

async function chat(t, options) {
  const server = createServer({ providers: [provider()], ...options });
  t.after(() => server.close());
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  const response = await fetch('http://127.0.0.1:' + server.address().port + '/api/chat', {
    method: 'POST', headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ session_id: 'new', prompt, receipt: 'forged' }),
  });
  const result = await response.json();
  assert.equal(response.status, 200, JSON.stringify(result));
  assert.ok(!JSON.stringify(result).includes('private-receipt'));
  return result;
}

test('only a bound recall can supply a receipt and it stays outside the prompt', async (t) => {
  for (const verifiedUse of [false, true]) {
    let record;
    let binding;
    const model = provider();
    const complete = model.complete.bind(model);
    model.complete = (sid, state) => {
      assert.ok(!JSON.stringify(state).includes('private-receipt'));
      return complete(sid, state);
    };
    await chat(t, { verifiedUse, providers: [model],
      recallClient: { recall: async (_, limit, b) => {
        binding = b;
        return { receipt: 'private-receipt', records: [] };
      } },
      captureClient: { recordTurn: async (r) => { record = r; return {}; } },
    });
    assert.equal(record.receipt, verifiedUse ? 'private-receipt' : undefined);
    assert.deepEqual(binding, verifiedUse ? { session_id: 'new', turn_id: record.turnId } : undefined);
  }
});

test('a bridge ignoring the binding cannot supply trial context', async (t) => {
  const result = await chat(t, { verifiedUse: true,
    recallClient: { recall: async () => ({ records: [{ id: 'foreign', text: 'Other scope.' }] }) },
  });
  assert.deepEqual(result.contextUsed, []);
});

const binary = process.env.PNEUMA_VERIFIED_BRIDGE;
test('scripted chat earns a verified citation through both HTTP layers',
  { skip: !binary, timeout: 30000 }, async (t) => {
    const root = await mkdtemp(join(tmpdir(), 'verified-chat-'));
    const child = spawn(binary, ['--vault', join(root, 'vault'), '--keys', join(root, 'keys')],
      { windowsHide: true, stdio: ['ignore', 'ignore', 'pipe'] });
    t.after(async () => {
      if (child.exitCode === null && child.signalCode === null) {
        const closed = once(child, 'exit');
        child.kill();
        await closed;
      }
      await rm(root, { recursive: true, force: true });
    });
    const lines = createInterface({ input: child.stderr });
    const [line] = await once(lines, 'line');
    assert.match(line, /^bridge listening at http:\/\/127\.0\.0\.1:\d+$/);
    const url = line.split(' ').at(-1);
    const captureClient = new CaptureClient(url);
    const recallClient = new RecallClient(url);
    const source = await captureClient.recordTurn({ sessionId: 'origin', turnId: '1',
      model: 'mock', prompt: 'Describe the panels', reply: prompt + '. ' + quote });
    const result = await chat(t, { captureClient, recallClient, verifiedUse: true });
    assert.equal(result.contextUsed[0].id, source.reply_id);
    assert.equal(result.record.reply_grade.linked, '3');
    assert.equal(result.record.reply_grade.constraint, '1');
    assert.equal(result.record.reply_grade.adaptation, '0');
    assert.equal(result.record.reply_grade.score, '0');
  });
