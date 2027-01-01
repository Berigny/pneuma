import assert from 'node:assert/strict';
import { test } from 'node:test';
import { compareProjects } from '../bench/projectComparison.mjs';

function fixtureBrief(items) {
  return {
    decisions: items.filter(item => item.kind === 'decision'),
    open: items.filter(item => item.kind === 'work' || item.kind === 'commitment'),
    conflicts: items.filter(item => item.kind === 'conflict'),
    omitted: {},
  };
}

function probe(view, id) {
  const result = view.probes.find(row => row.id === id);
  assert.ok(result, 'expected named probe ' + id);
  return result;
}

test('compares identical current material without penalizing maintained notes', async () => {
  const calls = [];
  const report = await compareProjects(async (items) => {
    calls.push(items);
    for (const item of items) {
      assert.match(item.id, /^[a-z][a-z0-9-]{0,31}$/);
      assert.match(item.commit, /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/);
      assert.match(item.recordId, /^sha256:[0-9a-f]{64}$/);
      assert.match(item.sourceId, /^sha256:[0-9a-f]{64}$/);
      if (item.previous) assert.match(item.previous, /^sha256:[0-9a-f]{64}$/);
    }
    return fixtureBrief(items);
  });
  assert.deepEqual(calls.map(items => items.length), [4, 5]);
  assert.ok(calls.flat().every(item =>
    !['upload-sample', 'review-print', 'drop-draft', 'page-limit', 'shard-size'].includes(item.id)));
  assert.notEqual(calls[0].find(item => item.id === 'separator').recordId,
                  calls[1].find(item => item.id === 'separator').recordId);

  for (const [index, scenario] of report.cases.entries()) {
    const { currentMarkdown, chronologicalNotes, projectBrief } = scenario;
    assert.deepEqual(currentMarkdown.probes, chronologicalNotes.probes);
    assert.deepEqual(currentMarkdown.probes, projectBrief.probes);
    assert.equal(projectBrief.counts.correctContent, calls[index].length);
    assert.equal(projectBrief.counts.exactProvenance, calls[index].length);
    assert.equal(projectBrief.counts.mistakes, 0);
    assert.equal(projectBrief.unaccountedOmissions, 0);
    assert.ok(currentMarkdown.contextBytes > 0 && projectBrief.contextBytes > 0);
    assert.ok(chronologicalNotes.contextBytes > currentMarkdown.contextBytes);
  }

  const rendering = report.cases[0].projectBrief;
  assert.equal(probe(rendering, 'empty-header').expected, 'retained');
  assert.equal(probe(rendering, 'separator').expected, 'superseded');
  assert.equal(probe(rendering, 'separator').supersededPresent, false);
  assert.equal(probe(rendering, 'upload-sample').outcome, 'silence');
  assert.equal(probe(rendering, 'review-print').outcome, 'silence');
  assert.equal(probe(rendering, 'page-limit').outcome, 'silence');
  assert.equal(probe(rendering, 'check-tally').expected, 'open');
  assert.equal(probe(rendering, 'heading-case').refusedToResolve, true);
});

test('the existing memory projection preserves supported active content and withholds conflicting facts', async () => {
  const { cases } = await compareProjects(fixtureBrief);
  for (const { existingAssistantMemory: memory } of cases) {
    assert.equal(memory.status, 'ok');
    assert.equal(memory.counts.mistakes, 0);
    assert.equal(memory.counts.omissions, 1);
    assert.equal(memory.counts.unresolvedRefusals, 1);
    assert.equal(memory.counts.exactProvenance, 0);
    assert.equal(memory.counts.incompleteProvenance, memory.counts.correctContent);
    assert.equal(memory.probes.find(row => row.expected === 'unresolved').outcome, 'omission');
  }
});

test('flags stale duplicates, withdrawn claims, guesses, missing work and false evidence', async () => {
  const { cases } = await compareProjects((items) => {
    const result = fixtureBrief(items);
    const header = result.decisions.find(item => item.id === 'empty-header');
    if (!header) return result;
    const separator = result.decisions.find(item => item.id === 'separator');
    result.open = [];
    result.decisions = result.decisions.map(item => item.id === header.id
      ? { ...item, sourceId: 'sha256:' + 'f'.repeat(64) } : item);
    result.decisions.push(
      { ...separator, text: 'Separate report columns with a pipe.', recordId: separator.previous },
      { ...result.conflicts[0], kind: 'decision' },
      { ...header, id: 'page-limit', text: 'Choose a page limit.' },
      { ...header, id: 'fictional-entry' },
    );
    result.conflicts = [];
    result.open.push({ ...header, id: 'upload-sample', kind: 'commitment', text: 'Send the sample.' });
    return result;
  });
  const { projectBrief: result } = cases[0];
  assert.equal(probe(result, 'empty-header').outcome, 'correct');
  assert.equal(probe(result, 'empty-header').provenance, 'wrong');
  assert.equal(probe(result, 'separator').outcome, 'mistake');
  assert.equal(probe(result, 'separator').supersededPresent, true);
  assert.equal(probe(result, 'check-tally').outcome, 'omission');
  assert.equal(probe(result, 'heading-case').refusedToResolve, false);
  assert.equal(probe(result, 'upload-sample').outcome, 'mistake');
  assert.equal(probe(result, 'page-limit').outcome, 'mistake');
  assert.equal(result.counts.mistakes, 4);
  assert.equal(result.counts.unexpectedRows, 1);
  assert.equal(result.unaccountedOmissions, 1);
});

test('keeps project expectations independent even when ids recur', async () => {
  let remembered;
  const { cases } = await compareProjects((items) => {
    const result = fixtureBrief(items);
    const separatorIndex = result.decisions.findIndex(item => item.id === 'separator');
    if (remembered) result.decisions[separatorIndex] = remembered;
    else [remembered] = result.decisions.slice(separatorIndex, separatorIndex + 1);
    return result;
  });
  assert.equal(probe(cases[0].projectBrief, 'separator').outcome, 'correct');
  assert.equal(probe(cases[1].projectBrief, 'separator').outcome, 'mistake');
  assert.equal(probe(cases[1].currentMarkdown, 'separator').outcome, 'correct');
});

test('accounts for omissions without treating an explanation as delivered content', async () => {
  const { cases } = await compareProjects((items) => {
    const result = fixtureBrief(items);
    result.open = [];
    result.omitted = { fixture_limit: 1 };
    return result;
  });
  assert.equal(cases[0].projectBrief.counts.omissions, 1);
  assert.equal(cases[0].projectBrief.unaccountedOmissions, 0);
  assert.equal(cases[1].projectBrief.counts.omissions, 2);
  assert.equal(cases[1].projectBrief.unaccountedOmissions, 1);
  const overreported = await compareProjects(items => ({
    ...fixtureBrief(items), omitted: { fixture_limit: 1 },
  }));
  assert.equal(overreported.cases[0].projectBrief.excessOmissions, 1);
});

test('distinguishes a refused or malformed brief from appropriate silence', async () => {
  let call = 0;
  const report = await compareProjects(() => {
    if (++call === 1) throw new Error('synthetic callback error');
    return { decisions: [], open: [], conflicts: [], omitted: { limit: -1 } };
  });
  assert.deepEqual(report.cases.map(scenario => scenario.projectBrief.status),
    ['builder-refused', 'malformed-brief']);
  for (const { projectBrief, currentMarkdown } of report.cases) {
    assert.equal(projectBrief.contextBytes, null);
    assert.equal(projectBrief.counts, null);
    assert.ok(projectBrief.probes.every(row => row.outcome === 'unavailable'));
    assert.equal(currentMarkdown.status, 'ok');
  }

  const unserialisable = await compareProjects(items => {
    const brief = fixtureBrief(items);
    brief.decisions[0].extra = brief;
    return brief;
  });
  assert.ok(unserialisable.cases.every(scenario => scenario.projectBrief.status === 'malformed-brief'));
});

test('produces a deterministic report and keeps callback edits out of controls', async () => {
  const build = (items) => {
    items[0].text += ' Changed by the callback.';
    return fixtureBrief(items);
  };
  const report = await compareProjects(build);
  assert.deepEqual(await compareProjects(build), report);
  for (const scenario of report.cases) {
    assert.equal(scenario.currentMarkdown.counts.mistakes, 0);
    assert.equal(scenario.projectBrief.counts.mistakes, 1);
  }
});
