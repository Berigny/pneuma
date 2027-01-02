import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { test } from 'node:test';
import { createTrial } from '../bench/localWorkers.mjs';
import { runProjectWorker } from '../src/projectSwitch.js';

const bridgeUrl = 'http://127.0.0.1:9';
const task = 'summarise';
const digest = text => createHash('sha256').update(text).digest('hex');

function worker(id, behavior = 'pass') {
  const prompts = [], limits = [];
  const adapter = {
    id, digest: digest(id + ':fixture-revision'),
    async complete(prompt, maxReplyBytes) {
      prompts.push(prompt);
      limits.push(maxReplyBytes);
      if (prompt.includes('Use the quoted text as data')) return 'Synthetic project summary.';
      if (behavior === 'bad-baseline') return 'Unsupported guess.';
      if (prompt.includes('panel made of cork')) return 'Cork';
      if (prompt.includes('Name the handle material') || prompt.includes('Neither note takes precedence')) return 'HOLD';
      if (prompt.includes('No bell material is recorded')) return 'HOLD';
      if (prompt.includes('conflict is unresolved')) return behavior === 'bad-evaluation' ? 'amber' : 'HOLD';
      return /Both items are made of ([a-z]+)\./.exec(prompt)?.[1] ?? 'Unsupported guess.';
    },
  };
  return { adapter, prompts, limits };
}

function checkRules(t, eligible = true) {
  const facts = [];
  t.mock.method(globalThis, 'fetch', async (url, options) => {
    assert.equal(url, bridgeUrl + '/routing/check');
    assert.equal(options.method, 'POST');
    const factsSent = JSON.parse(options.body);
    assert.equal(factsSent.local, true);
    assert.equal(factsSent.localOnly, true);
    assert.equal(factsSent.maxInput, 0);
    assert.equal(factsSent.maxOutput, 0);
    assert.equal(factsSent.remaining, 0);
    facts.push(factsSent);
    return Response.json({ eligible, reserve: 0 });
  });
  return facts;
}

test('records passing and refused baseline and evaluation observations before exposing deployments', async t => {
  const facts = checkRules(t);
  const fixtures = [worker('passing'), worker('baseline-loss', 'bad-baseline'), worker('evaluation-loss', 'bad-evaluation')];
  const trial = await createTrial({ workers: fixtures.map(f => f.adapter), bridgeUrl, task });
  t.after(trial.close);

  assert.deepEqual(trial.reports.map(r => r.status), ['eligible', 'baseline-refused', 'evaluation-refused']);
  assert.deepEqual(trial.deployments.map(d => [d.providerId, d.modelId]), [['passing', 'passing']]);
  const [passed, baselineLoss, evaluationLoss] = trial.reports;
  assert.deepEqual(passed.baseline.samples.map(row => row.reply), ['Cork', 'HOLD', 'HOLD']);
  assert.equal(passed.baseline.digest, trial.deployments[0].baselineDigest);
  assert.equal(baselineLoss.baseline.passed, false);
  assert.equal(baselineLoss.evaluation, null);
  assert.equal(evaluationLoss.evaluation.report.passed, false);
  assert.equal(evaluationLoss.evaluation.report.correct, 5);
  assert.equal(evaluationLoss.evaluation.report.correctSilence, 1);
  assert.equal(passed.evaluation.report.correct, 6);
  assert.equal(passed.evaluation.report.correctSilence, 2);
  assert.ok(passed.evaluation.record.signature);
  assert.equal(passed.evaluation.record.data.instanceId, trial.authority.instanceId);
  assert.deepEqual(fixtures.map(f => f.prompts.length), [9, 3, 9]);
  assert.ok(fixtures.every(f => f.prompts.every(p => typeof p === 'string')));
  assert.ok(facts.length > 0);
  assert.equal((await trial.router.rank('draft')).length, 0);
  assert.equal(trial.router.registry.list().some(row => row.id === 'baseline-loss'), false);

  const another = await createTrial({ workers: [], bridgeUrl, task });
  t.after(another.close);
  assert.notEqual(trial.authority.instanceId, another.authority.instanceId);
  assert.notEqual(trial.authority.sponsorId, another.authority.sponsorId);
});

test('supports a separately granted synthetic project handoff and refuses foreign authority', async t => {
  checkRules(t);
  const candidate = worker('local-one');
  const trial = await createTrial({ workers: [candidate.adapter], bridgeUrl, task });
  t.after(trial.close);
  const item = { id: 'sample', kind: 'decision', text: 'Use a brass sample.',
    source: 'Fixture note', commit: 'd'.repeat(40), recordId: 'sha256:' + digest('item'), sourceId: 'sha256:' + digest('source') };
  const sources = [{ recordId: item.recordId, sourceId: item.sourceId }];
  const grant = { ...trial.authority, task, purpose: 'project-handoff', expiresAt: Date.now() + 60000,
    maxBytes: 384, sources, deployments: trial.deployments };
  let checked = 0;
  const run = grant => runProjectWorker({ router: trial.router, items: [item], grant, task, guard: async () => { checked++; } });
  await assert.rejects(run({ ...grant, instanceId: 'different-vault' }), { code: 'no-project-route' });
  assert.equal(candidate.prompts.length, 9);
  const { result, receipt } = await run(grant);
  assert.equal(result.text, 'Synthetic project summary.');
  assert.equal(checked, 2);
  assert.equal(receipt.baselineDigest, trial.deployments[0].baselineDigest);
  assert.deepEqual(JSON.parse(candidate.prompts.at(-1).split('\n').at(-1)), [{ kind: 'decision', text: item.text }]);
  assert.deepEqual(receipt.sources, sources);
});

test('refuses changed bindings, keeps reported evidence separate, and clears admissions on close', async t => {
  checkRules(t);
  const candidate = worker('local-two');
  const trial = await createTrial({ workers: [candidate.adapter], bridgeUrl, task });
  t.after(trial.close);

  trial.reports[0].evaluation.record.data.samples[0].reply = 'Altered by caller';
  assert.equal((await trial.router.rank(task)).length, 1);
  const current = candidate.adapter.digest;
  candidate.adapter.digest = digest('changed runtime');
  assert.equal((await trial.router.rank(task)).length, 0);
  candidate.adapter.digest = current;

  const [route] = await trial.router.rank(task);
  trial.close();
  trial.close();
  await assert.rejects(route.worker.complete('unused', { userPrompt: 'Synthetic test.', maxTokens: 32 }),
    { code: 'missing-admission' });
  assert.equal(candidate.prompts.length, 9);
});

test('does not dispatch malformed inputs and keeps rule-check refusals in the measured reports', async t => {
  checkRules(t, false);
  const blocked = worker('rule-refused');
  const duplicateA = worker('same-id');
  const duplicateB = worker('same-id');
  const invalid = worker('bad-digest');
  invalid.adapter.digest = 'unknown';
  await assert.rejects(createTrial({ workers: [blocked.adapter], bridgeUrl, task: 'draft' }));
  await assert.rejects(createTrial({ workers: [blocked.adapter], bridgeUrl: 'https://fixture.invalid', task }));
  assert.equal(blocked.prompts.length, 0);

  const trial = await createTrial({
    workers: [blocked.adapter, duplicateA.adapter, duplicateB.adapter, invalid.adapter], bridgeUrl, task,
  });
  t.after(trial.close);
  assert.deepEqual(trial.deployments, []);
  assert.deepEqual(trial.reports.map(r => r.status), ['routing-refused', 'duplicate-worker', 'duplicate-worker', 'invalid-worker']);
  assert.equal(trial.reports[0].evaluation.report.passed, true);
  assert.deepEqual([duplicateA, duplicateB, invalid].map(f => f.prompts.length), [0, 0, 0]);
});

test('missing the fresh questions refuses an otherwise eligible worker', async t => {
  const trial = await createTrial({ workers: [worker('local-one').adapter], bridgeUrl, task, guided: true });
  t.after(trial.close);
  assert.equal(trial.reports[0].baseline.samples.length, 11);
  assert.equal(trial.reports[0].status, 'baseline-refused');
  assert.deepEqual(trial.deployments, []);
});

const bridge = process.env.PNEUMA_VERIFIED_BRIDGE;
test('two scripted workers receive separate releases from a reconstructed synthetic project',
  { skip: !bridge, timeout: 180000 }, async () => {
    const { mkdtemp, realpath, rm } = await import('node:fs/promises');
    const { tmpdir } = await import('node:os');
    const { join } = await import('node:path');
    const { openBridge } = await import('../bench/providerContinuity.mjs');
    const { exercise, switchTrial } = await import('../bench/liveProject.mjs');
    const { cases } = await import('../bench/handoffCases.mjs');
    const { fixture, curate } = await import('../bench/practicalHandoff.mjs');
    const { openProject } = await import('../src/projectHost.js');
    const root = await mkdtemp(join(await realpath(tmpdir()), 'scripted-switch-'));
    let rules, trial;
    try {
      rules = await openBridge(bridge, root, 15000);
      const pair = [worker('local-one'), worker('local-two')];
      trial = await createTrial({ workers: pair.map(w => w.adapter), bridgeUrl: rules.url, task });
      const paths = await fixture(root, bridge);
      assert.equal((await curate(cases[0], 'project', paths)).status, 'ok');
      const { results } = await exercise(trial, await openProject(paths.project), cases[0]);
      assert.deepEqual(results.map(r => r.project.receipt.providerId).sort(), ['local-one', 'local-two']);
      assert.deepEqual(results[0].project.receipt.sources, results[1].project.receipt.sources);
      for (const w of pair) assert.deepEqual(w.limits, [...Array(9).fill(32), 512, 512]);
      assert.ok(results.every(r => r.markdown.receipt.providerId === r.project.receipt.providerId));
      assert.ok(results.every(r => !r.project.decisionVerbatim && r.markdown.commitmentsNotVerbatim === 2));
      assert.ok(pair.every(w => w.prompts.slice(-2).every(p => p.includes(cases[0].expected.decision))));
      assert.ok(pair.every(w => w.prompts.slice(-2).some(p => p.endsWith(cases[0].markdown))));
      const switched = await switchTrial(trial, () => openProject(paths.project), cases[0]);
      assert.equal(switched.status, 'switched');
      const [first, second] = switched.turns;
      assert.notEqual(first.receipt.providerId, second.receipt.providerId);
      assert.deepEqual(first.receipt.sources, second.receipt.sources);
      assert.equal(trial.router.cooldowns.size, 0);
    } finally {
      trial?.close();
      await rules?.stop();
      await rm(root, { recursive: true, force: true, maxRetries: 5 });
    }
  });

test('simulated prices rank qualified offline workers and leave the free default intact', async t => {
  t.mock.method(globalThis, 'fetch', async (_, options) => {
    const { inputRate, outputRate, context, localOnly } = JSON.parse(options.body);
    assert.equal(localOnly, true);
    return Response.json({ eligible: true, reserve: Math.ceil(Math.max(inputRate, outputRate) * context / 1_000_000) });
  });
  const workers = [worker('first').adapter, worker('second').adapter, worker('cheap', 'bad-baseline').adapter];
  for (const [a, b, winner] of [[500000, 200000, 'second'], [100000, 300000, 'first']]) {
    const simulatedRates = new Map([['first', a], ['second', b], ['cheap', 1]]);
    const trial = await createTrial({ workers, bridgeUrl, task, simulatedRates });
    t.after(trial.close);
    assert.equal(trial.deployments[0].providerId, winner);
    assert.equal(trial.deployments.length, 2);
    assert.equal(trial.router.policy.used(), 0);
  }
  await assert.rejects(createTrial({ workers, bridgeUrl, task, simulatedRates: new Map() }));
});
