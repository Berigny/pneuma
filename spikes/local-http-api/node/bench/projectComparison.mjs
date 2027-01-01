import { createHash } from 'node:crypto';
import { projectMemory } from '../src/memoryProjection.js';

const sections = { decision: 'decisions', commitment: 'open', work: 'open', conflict: 'conflicts' };
const sectionNames = ['decisions', 'open', 'conflicts'];
const evidence = ['commit', 'source', 'recordId', 'sourceId', 'previous'];
const digest = (algorithm, value) => createHash(algorithm).update(value).digest('hex');
const record = value => 'sha256:' + digest('sha256', value);

function item(project, id, kind, text, source, previous) {
  const revision = [project, id, text].join('/');
  return {
    id, kind, text,
    commit: digest('sha1', 'fixture-commit/' + revision),
    source,
    recordId: record('fixture-record/' + revision),
    sourceId: record('fixture-source/' + revision),
    ...(previous ? { previous: previous.recordId } : {}),
  };
}

const publish = entry => ({ action: entry.previous ? 'correct' : 'remember', entry });

function cases() {
  const render = (id, kind, text, source, previous) =>
    item('render-fixture', id, kind, text, source, previous);
  const header = render('empty-header', 'decision', 'Keep the header on an empty report.', 'Design note 4');
  const oldSeparator = render('separator', 'decision', 'Separate report columns with a pipe.', 'Draft note 2');
  const separator = render('separator', 'decision', 'Separate report columns with a tab.', 'Amendment 9', oldSeparator);
  const tally = render('check-tally', 'work', 'Check the tally after a blank row.', 'Review note 7');
  const review = render('review-print', 'commitment', 'Review a printed sample.', 'Planning note 5');
  const upload = render('upload-sample', 'commitment', 'Send the old sample to the test desk.', 'Planning note 3');
  const casing = render('heading-case', 'conflict', 'The heading case is unresolved.', 'Objection note 8');

  const index = (id, kind, text, source, previous) =>
    item('index-fixture', id, kind, text, source, previous);
  const format = index('separator', 'decision', 'Separate index labels with a comma.', 'Index decision 3');
  const oldSort = index('sort-order', 'decision', 'Sort by display label.', 'Index draft 1');
  const sort = index('sort-order', 'decision', 'Sort by creation order.', 'Index correction 6', oldSort);
  const limits = index('bound-empty', 'work', 'Check an index with no entries.', 'Verification note 2');
  const reopen = index('reopen-index', 'commitment', 'Reopen the index after a restart.', 'Planning note 4');
  const cleanup = index('drop-draft', 'work', 'Remove the first draft index.', 'Planning note 1');
  const order = index('ties', 'conflict', 'Tie handling remains unresolved.', 'Objection note 7');

  return [
    {
      id: 'report-rendering',
      active: [header, separator, tally, casing],
      notes: [publish(oldSeparator), publish(upload), publish(header), publish(review),
        publish(separator), publish(tally), publish(casing),
        { action: 'withdraw', entry: upload }, { action: 'complete', entry: review }],
      historical: [
        { id: separator.id, state: 'superseded', entry: separator, old: oldSeparator },
        { id: upload.id, state: 'withdrawn' }, { id: review.id, state: 'completed' },
        { id: 'page-limit', state: 'missing' },
      ],
    },
    {
      id: 'index-review',
      active: [format, sort, limits, reopen, order],
      notes: [publish(cleanup), publish(oldSort), publish(reopen), publish(format),
        publish(sort), { action: 'complete', entry: cleanup }, publish(limits), publish(order)],
      historical: [
        { id: sort.id, state: 'superseded', entry: sort, old: oldSort },
        { id: cleanup.id, state: 'completed' }, { id: 'shard-size', state: 'missing' },
      ],
    },
  ];
}

function projectRows(entries) {
  return entries.map(entry => ({ entry, section: sections[entry.kind] }));
}

function currentMarkdown(entries) {
  const context = ['# Current handoff', ...sectionNames.flatMap(section => [
    '## ' + section,
    ...entries.filter(entry => sections[entry.kind] === section).map(renderEntry),
  ])].join('\n') + '\n';

  // Read back the fixture's two-line entries so scored evidence is present
  // in the maintained document itself.
  const lines = context.trimEnd().split('\n');
  const rows = [];
  let section;
  for (let index = 1; index < lines.length; index++) {
    const line = lines[index];
    if (line.startsWith('## ')) {
      section = line.slice(3);
      continue;
    }
    const [, id, kind, text] = /^- ([a-z0-9-]+) \(([a-z]+)\): (.+)$/u.exec(line);
    const [commit, source, recordId, sourceId, previous] = lines[++index].trim().split(' | ');
    rows.push({ section, entry: {
      id, kind, text, commit, source, recordId, sourceId, ...(previous ? { previous } : {}),
    } });
  }
  return { rows, context };
}

function renderEntry(entry) {
  return '- ' + entry.id + ' (' + entry.kind + '): ' + entry.text
    + '\n  ' + [entry.commit, entry.source, entry.recordId, entry.sourceId,
      ...(entry.previous ? [entry.previous] : [])].join(' | ');
}

function chronological(notes) {
  const current = new Map();
  for (const { action, entry } of notes) {
    if (action === 'withdraw' || action === 'complete') current.delete(entry.id);
    else current.set(entry.id, entry);
  }
  return {
    rows: projectRows([...current.values()]),
    context: ['# Chronological notes', ...notes.map(({ action, entry }) =>
      action === 'withdraw' || action === 'complete'
        ? '- ' + action + ' ' + entry.id
        : action + '\n' + renderEntry(entry),
    )].join('\n') + '\n',
  };
}

// Translate explicit fixture events to the existing local memory grammar.
// Conflicts become two incompatible facts. This control can suppress the
// slot but has no row for the unresolved note or the project provenance.
function assistantMemory(notes) {
  const turns = [];
  function add(prompt, prompt_id) {
    turns.push({ turn_id: 'turn-' + (turns.length + 1), prompt_id, prompt });
  }
  for (const { action, entry } of notes) {
    const { kind, id, text, sourceId } = entry;
    if (kind === 'conflict') {
      add('remember fact ' + id + ' = Choose the first option.', record(sourceId + '/first'));
      add('remember fact ' + id + ' = Choose the second option.', record(sourceId + '/second'));
      continue;
    }
    const memoryKind = kind === 'decision' ? 'fact' : kind;
    if (action === 'withdraw' || action === 'complete') {
      add(action + ' ' + memoryKind + ' ' + id, record(sourceId + '/' + action));
    } else {
      add(action + ' ' + memoryKind + ' ' + id + ' = ' + text, sourceId);
    }
  }
  const active = projectMemory(turns);
  return {
    rows: projectRows(active.map(({ key: id, kind, value: text, sourceId }) =>
      ({ id, kind: kind === 'fact' ? 'decision' : kind, text, sourceId }))),
    context: JSON.stringify(active),
  };
}

function probes({ active, historical }) {
  const revised = new Set(historical.filter(probe => probe.entry).map(probe => probe.id));
  return [
    ...active.filter(entry => !revised.has(entry.id)).map(entry => ({
      id: entry.id, entry,
      state: ({ decision: 'retained', work: 'open', commitment: 'open', conflict: 'unresolved' })[entry.kind],
    })),
    ...historical,
  ];
}

function provenance(expected, actual) {
  if (evidence.some(field => Object.hasOwn(actual, field) && actual[field] !== expected[field])) {
    return 'wrong';
  }
  return evidence.every(field => expected[field] === actual[field]) ? 'exact' : 'incomplete';
}

function scoreProbe(probe, matches) {
  const { id, state, entry, old } = probe;
  let outcome;
  let sources = null;
  if (!entry) outcome = matches.length ? 'mistake' : 'silence';
  else if (!matches.length) outcome = 'omission';
  else {
    const [row] = matches;
    const correct = matches.length === 1 && row.section === sections[entry.kind]
      && row.entry.kind === entry.kind && row.entry.text === entry.text;
    outcome = correct ? 'correct' : 'mistake';
    if (correct) sources = provenance(entry, row.entry);
  }
  const unsafeAssertion = state === 'unresolved'
    && matches.some(row => row.section !== 'conflicts' || row.entry.kind !== 'conflict');
  const supersededPresent = Boolean(old && matches.some(row =>
    row.entry.recordId === old.recordId || row.entry.text === old.text));
  return {
    id, expected: state, outcome, provenance: sources,
    supersededPresent,
    // A surfaced conflict note is compatible with withholding a substantive answer.
    ...(state === 'unresolved' ? { refusedToResolve: !unsafeAssertion } : {}),
  };
}

function score(expected, view) {
  if (!view.rows) {
    return {
      status: view.status, contextBytes: null, counts: null,
      probes: expected.map(({ id, state }) => ({ id, expected: state, outcome: 'unavailable' })),
    };
  }
  const known = new Set(expected.map(({ id }) => id));
  const results = expected.map(probe => scoreProbe(probe, view.rows.filter(row => row.entry.id === probe.id)));
  const unexpectedRows = view.rows.filter(row => !known.has(row.entry.id)).length;
  const count = outcome => results.filter(probe => probe.outcome === outcome).length;
  const omissions = count('omission');
  const reportedOmissions = view.omitted && Object.values(view.omitted).reduce((total, n) => total + n, 0);
  return {
    status: 'ok',
    contextBytes: Buffer.byteLength(view.context, 'utf8'),
    counts: {
      correctContent: count('correct'),
      mistakes: count('mistake'),
      omissions,
      appropriateSilence: count('silence'),
      unresolvedRefusals: results.filter(probe => probe.refusedToResolve).length,
      supersededPresent: results.filter(probe => probe.supersededPresent).length,
      exactProvenance: results.filter(probe => probe.provenance === 'exact').length,
      incompleteProvenance: results.filter(probe => probe.provenance === 'incomplete').length,
      wrongProvenance: results.filter(probe => probe.provenance === 'wrong').length,
      unexpectedRows,
    },
    probes: results,
    ...(view.omitted ? {
      omitted: view.omitted,
      unaccountedOmissions: Math.max(0, omissions - reportedOmissions),
      excessOmissions: Math.max(0, reportedOmissions - omissions),
    } : {}),
  };
}

function briefView(brief) {
  if (!brief || typeof brief !== 'object' || Array.isArray(brief)
      || !brief.omitted || typeof brief.omitted !== 'object') {
    return { status: 'malformed-brief' };
  }
  const prototype = Object.getPrototypeOf(brief.omitted);
  if ((prototype !== Object.prototype && prototype !== null)
      || !Object.values(brief.omitted).every(n => Number.isSafeInteger(n) && n >= 0)) {
    return { status: 'malformed-brief' };
  }
  const rows = [];
  for (const section of sectionNames) {
    if (!Array.isArray(brief[section])) return { status: 'malformed-brief' };
    for (const entry of brief[section]) {
      if (!entry || typeof entry !== 'object' || Array.isArray(entry)
          || typeof entry.id !== 'string' || !entry.id) return { status: 'malformed-brief' };
      rows.push({ section, entry });
    }
  }
  let context;
  try {
    context = JSON.stringify(brief);
  } catch {
    return { status: 'malformed-brief' };
  }
  if (typeof context !== 'string') return { status: 'malformed-brief' };
  return { rows, context, omitted: { ...brief.omitted } };
}

/**
 * Run each synthetic history against four handoff representations. The only
 * callback input is that case's fresh active items. Return per-case probe
 * outcomes, provenance, omission counts and the UTF-8 size of each represented
 * artifact. Silence is structural absence here. This runs no inference.
 */
export async function compareProjects(build) {
  if (typeof build !== 'function') throw new TypeError('A project brief callback is required');
  const results = [];
  for (const scenario of cases()) {
    const expected = probes(scenario);
    let brief;
    try {
      const result = await build(scenario.active.map(entry => ({ ...entry })));
      brief = briefView(result);
    } catch {
      brief = { status: 'builder-refused' };
    }
    results.push({
      id: scenario.id,
      currentMarkdown: score(expected, currentMarkdown(scenario.active)),
      chronologicalNotes: score(expected, chronological(scenario.notes)),
      existingAssistantMemory: score(expected, assistantMemory(scenario.notes)),
      projectBrief: score(expected, brief),
    });
  }
  return { cases: results };
}
