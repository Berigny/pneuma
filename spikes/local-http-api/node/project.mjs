#!/usr/bin/env node
// Explicit local actions. Text, references and credentials stay out of argv.
import { createInterface } from 'node:readline';
import { enrollProject, openProject } from './src/projectHost.js';

const help = [
  'Project handoff · local synthetic trial',
  'Run in an enrolled Git folder with PNEUMA_PROJECT_HOME, PNEUMA_PROJECT_CREDENTIAL and PNEUMA_VERIFIED_BRIDGE.',
  '  init                         Enrol this project with new private state and credential paths',
  '  record [decision|work|commitment|conflict]  Select a source and record one statement',
  '  resume [json]                Review the current project without inference',
  '  correct | complete | withdraw | erase      Select a current record to change',
  '  witness | recover            Save a new witness or check a restored copy against it',
  'Witness operations use PNEUMA_PROJECT_WITNESS. Erase destroys only the selected live version.',
  'Local files and printed exports remain sensitive. No copies outside the vault are erased.',
].join('\n');

async function main([action = 'help', option, ...extra]) {
  if (extra.length || (option && action !== 'record' && action !== 'resume')) throw Error();
  if (action === 'help' || action === '--help') return help;
  const options = { directory: process.cwd(), bridge: process.env.PNEUMA_VERIFIED_BRIDGE,
    stateDir: process.env.PNEUMA_PROJECT_HOME, credentialPath: process.env.PNEUMA_PROJECT_CREDENTIAL };
  if (action === 'init') {
    await enrollProject(options);
    return 'Enrolled. Retain the separate credential and save a witness after changes.';
  }
  const path = process.env.PNEUMA_PROJECT_WITNESS;
  if (['recover', 'witness'].includes(action) && !path) throw Error();
  const project = await openProject(options, {
    maxBytes: Number(process.env.PNEUMA_PROJECT_BYTES ?? 8192),
    witness: action === 'recover' ? path : undefined,
  });
  if (action === 'witness') {
    await project.saveWitness(path);
    return 'New witness saved. Retain it separately from the backup.';
  }
  if (action === 'resume' || action === 'recover') {
    if (option && option !== 'json') throw Error();
    return option === 'json' ? JSON.stringify(project.brief) : project.markdown();
  }
  const terminal = process.stdin.isTTY && process.stderr.isTTY;
  const lines = createInterface({ input: process.stdin, crlfDelay: Infinity });
  const input = lines[Symbol.asyncIterator]();
  async function ask(label) {
    if (terminal) process.stderr.write(label + ' ');
    const { value, done } = await input.next();
    if (done || !value.trim()) throw Error();
    return value.trim();
  }
  async function fields() {
    return { source: await ask('Source reference (e.g. ADR-7 or issue 42):'), text: await ask('Selected statement:') };
  }
  try {
    if (action === 'record') {
      const kind = option ?? await ask('Choose decision, work, commitment or conflict:');
      return JSON.stringify(await project.change({ action, kind, ...await fields() }));
    }
    if (!['correct', 'complete', 'withdraw', 'erase'].includes(action)) throw Error();
    const { decisions, open, conflicts } = project.brief;
    const choices = [...decisions, ...open, ...conflicts];
    if (!choices.length) throw Error();
    if (terminal) choices.forEach((c, i) => process.stderr.write(
      (i + 1) + '. ' + c.kind + ' · ' + c.text + ' (' + c.source + ')\n'));
    const ref = await ask('Item number:');
    // Automation must name the exact version previously inspected.
    const item = terminal ? choices[Number(ref) - 1] : choices.find(c => c.recordId === ref);
    if (!item) throw Error();
    if (action === 'erase') {
      if (await ask('Type ERASE to destroy this version:') !== 'ERASE') throw Error();
      await project.erase(item.id);
      return 'Erased this version. Earlier versions and separate copies are unaffected.';
    }
    const more = action === 'correct' ? await fields() : {};
    return JSON.stringify(await project.change({ action, id: item.id, ...more }));
  } finally {
    lines.close();
  }
}

try {
  process.stdout.write(await main(process.argv.slice(2)) + '\n');
} catch {
  process.stderr.write('Project request refused. Check the selected project, source, access and current version. Resume before retrying.\n');
  process.exitCode = 1;
}
