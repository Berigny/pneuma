// A person maintains two synthetic handoffs. Only the timing and outcome
// report survives cleanup. The resumed coding action is scripted.
import { randomInt } from 'node:crypto';
import { mkdtemp, realpath, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { createInterface } from 'node:readline/promises';
import { fileURLToPath } from 'node:url';
import { fixture, coldAttempt } from './practicalHandoff.mjs';
import { cases } from './handoffCases.mjs';
import { enrollProject, openProject } from '../src/projectHost.js';

function instructions(event, prior) {
  const { action, text, source, kind } = event;
  const target = prior ? ' [' + prior.source + '] ' + prior.text : '';
  return action + (kind ? ' ' + kind : '') + target + (text ? '\n  ' + source + '\n  ' + text : '');
}

async function capture(project, event, ask) {
  const host = await openProject(project);
  const { action, kind } = event;
  const edit = { action };
  if (action === 'record') edit.kind = kind;
  else {
    const choices = [...host.brief.decisions, ...host.brief.open];
    choices.forEach(({ kind, source, text }, i) => console.error(i + 1, kind, source, text));
    const ref = await ask('Item number');
    if (!/^[1-9]\d*$/.test(ref) || !choices[Number(ref) - 1]) throw Error();
    edit.id = choices[Number(ref) - 1].id;
  }
  if (event.text) {
    edit.source = await ask('Source reference');
    edit.text = await ask('Statement');
  }
  await host.change(edit);
}

export async function runOperatorCase(root, arm, scenario, bridge, ask) {
  const dir = await mkdtemp(join(root, 'case-'));
  const paths = await fixture(dir, bridge);
  const ready = async label => {
    if (await ask(label + ' Press Enter to continue or type Q to stop.')) throw Error();
  };
  if (arm === 'project') {
    await enrollProject(paths.project);
    console.error('Enter only the synthetic source and statement shown. Select the old item when prompted.');
  } else {
    await writeFile(paths.markdown, '# Active items\n', { flag: 'wx' });
    console.error('Open in a local plain text editor with no automatic assistance. Save after each edit.');
    console.error(paths.markdown);
    console.error('Keep one line per current item, for example "- decision: Sample." then "  Source ADR-1" on a new line.');
    console.error('Replace corrected entries and remove withdrawn or completed ones. Keep the supplied wording exactly.');
  }
  await ready('Ready for ' + scenario.id + ' using ' + arm + '?');
  const active = new Map();
  const intervals = [];
  for (const event of scenario.events) {
    const { slot, action } = event;
    const prior = active.get(slot);
    const started = performance.now();
    console.error(instructions(event, prior));
    if (arm === 'project') {
      try {
        await capture(paths.project, event, ask);
      } catch {
        intervals.push({ action, elapsedMs: performance.now() - started });
        return { arm, id: scenario.id, intervals, stopped: 'refused' };
      }
    } else {
      await ready('Save this edit.');
    }
    intervals.push({ action, elapsedMs: performance.now() - started });
    if (event.text) active.set(slot, event);
    else active.delete(slot);
  }
  if (arm === 'markdown') await ready('Close the file.');
  const resume = await coldAttempt(arm, paths, join(dir, 'observations.json'), scenario);
  return { arm, id: scenario.id, intervals, resume };
}

async function main() {
  const bridge = process.env.PNEUMA_VERIFIED_BRIDGE;
  if (!bridge || !process.stdin.isTTY || !process.stderr.isTTY) throw Error();
  const root = await mkdtemp(join(await realpath(tmpdir()), 'operator-'));
  const input = createInterface({ input: process.stdin, output: process.stderr, crlfDelay: Infinity });
  const lines = input[Symbol.asyncIterator]();
  const ask = async label => {
    process.stderr.write(label + ' ');
    const line = await lines.next();
    if (line.done) throw Error();
    return line.value.trim();
  };
  try {
    const order = randomInt(2) ? ['project', 'markdown'] : ['markdown', 'project'];
    const tasks = randomInt(2) ? [cases[0], cases[3]] : [cases[3], cases[0]];
    console.error('Use only the supplied synthetic examples. Each method has eight edits. The timer includes machine waits.');
    const results = [];
    for (const [index, arm] of order.entries()) results.push(await runOperatorCase(root, arm, tasks[index], bridge, ask));
    console.log(JSON.stringify({ version: 'operator-handoff/1', results }));
  } finally {
    input.close();
    await rm(root, { recursive: true, force: true, maxRetries: 5 });
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch(() => {
    console.error('Trial stopped. Use an interactive terminal and the verified bridge.');
    process.exitCode = 1;
  });
}
