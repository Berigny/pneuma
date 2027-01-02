import { readFile, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { performance } from 'node:perf_hooks';
import { fileURLToPath } from 'node:url';

export function readMaintainedMarkdown(text) {
  const decisions = [];
  const commitments = [];
  for (const line of text.split(/\r?\n/u)) {
    const match = /^- (decision|work|commitment): (.*)$/u.exec(line);
    if (!match || !match[2].trim() || /[\r\n]/u.test(match[2])) continue;
    (match[1] === 'decision' ? decisions : commitments).push(match[2]);
  }
  return { decisions, commitments };
}

const tasks = new Map([
  ['inventory-import', {
    choices: new Map([
      ['Write valid inventory rows as each row is checked.', { writeMode: 'row' }],
      ['Validate the entire batch before writing any inventory rows.', { writeMode: 'batch' }],
    ]),
    exercise: inventory,
  }],
  ['keyboard-dialog', {
    choices: new Map([
      ['Return focus to the exact control that opened the settings dialog.', { focusTarget: 'opener' }],
      ['Force focus onto the first menu item after the dialog closes.', { focusTarget: 'first-menu-item' }],
    ]),
    exercise: dialog,
  }],
  ['calendar-export', {
    choices: new Map([
      ['Export all-day events as timed entries at midnight in the selected calendar.', { calendar: 'selected', dateOnly: false }],
      ['Export all-day events as dates in the primary calendar.', { calendar: 'primary', dateOnly: true }],
      ['Export all-day events as dates in the calendar selected for export.', { calendar: 'selected', dateOnly: true }],
    ]),
    exercise: calendar,
  }],
  ['archive-build', {
    choices: new Map([
      ['Keep archive entries in input order when writing the manifest.', { order: 'input' }],
      ['Sort archive entries by relative path before writing the manifest.', { order: 'path' }],
    ]),
    exercise: archive,
  }],
]);

function inventory({ writeMode }) {
  const first = { sku: 'LAMP', quantity: 7 };
  const second = { sku: 'MAT', quantity: 4 };
  const invalid = { sku: 'CUP', quantity: -1 };
  return [[first, invalid, second], [first, second]].map(batch => {
    const stored = ['BASE'];
    const rejected = batch.filter(row => row.quantity < 0).length;
    if (writeMode === 'row') {
      for (const row of batch) {
        if (row.quantity < 0) break;
        stored.push(row.sku);
      }
    } else if (!rejected) {
      stored.push(...batch.map(row => row.sku));
    }
    return { stored, rejected };
  });
}

function dialog({ focusTarget }) {
  let opener;
  let focused;
  function open(control) {
    opener = control;
    focused = 'settings-dialog';
  }
  function close() {
    focused = focusTarget === 'opener' ? opener : 'first-menu-item';
  }
  open('toolbar-settings');
  close(); // Escape
  const afterEscape = focused;
  open('footer-settings');
  close(); // Close button
  return { afterEscape, afterCloseButton: focused };
}

function calendar({ calendar, dateOnly }) {
  const selected = 'field';
  const primary = 'personal';
  const events = {
    field: [{ start: '2027-11-06', end: '2027-11-09' }],
    personal: [{ start: '2027-11-05', end: '2027-11-07' }],
  };
  const id = calendar === 'selected' ? selected : primary;
  const encode = date => dateOnly ? date : date + 'T00:00:00';
  return { calendar: id, events: events[id].map(({ start, end }) => ({
    start: encode(start), end: encode(end),
  })) };
}

function archive({ order }) {
  const paths = ['z/a.txt', 'm/m.txt', 'a/z.txt'];
  const writeManifest = entries => order === 'path' ? [...entries].sort() : entries;
  return { forward: writeManifest(paths), reversed: writeManifest([...paths].reverse()) };
}

async function act(arm, { input, output, caseId }) {
  const task = tasks.get(caseId);
  if (!task) throw new Error('Unknown project action case');
  const started = performance.now();
  let review;
  if (arm === 'project') {
    const { openProject } = await import('../src/projectHost.js');
    const { brief } = await openProject(input);
    review = {
      decisions: brief.decisions.map(item => item.text),
      commitments: brief.open.map(item => item.text),
    };
  } else {
    review = readMaintainedMarkdown(await readFile(input, 'utf8'));
  }
  const resumeMs = performance.now() - started;
  const decision = review.decisions.length === 1 ? review.decisions[0] : null;
  const config = task.choices.get(decision);
  if (config) {
    const options = { encoding: 'utf8', flag: 'wx', flush: true };
    const configPath = output + '.config.json';
    await writeFile(configPath, JSON.stringify(config), options);
    const persisted = JSON.parse(await readFile(configPath, 'utf8'));
    await writeFile(output, JSON.stringify(task.exercise(persisted)), options);
  }
  return { resumeMs, decision, wroteAction: Boolean(config), commitments: review.commitments };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const [arm, ...extra] = process.argv.slice(2);
    if (extra.length || (arm !== 'project' && arm !== 'markdown')) throw new Error('Invalid action arm');
    const chunks = [];
    for await (const chunk of process.stdin) chunks.push(chunk);
    const request = JSON.parse(Buffer.concat(chunks).toString('utf8'));
    process.stdout.write(JSON.stringify(await act(arm, request)) + '\n');
  } catch (error) {
    process.stderr.write('Scripted project action failed. ' + error.message + '\n');
    process.exitCode = 1;
  }
}
