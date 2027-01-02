#!/usr/bin/env node
// Explicit local actions. Text, references and credentials stay out of argv.
import { inspectCheckout, linkArtifact, sinceHandoff } from './src/checkoutReview.js';
import { createInterface } from 'node:readline';
import { enrollProject, openProject } from './src/projectHost.js';

import { approveProposal, grantResume, pairClient, cancel } from './src/projectProposal.js';

const help = [
  'Project handoff · local synthetic trial',
  'Run in an enrolled Git folder with PNEUMA_PROJECT_HOME, PNEUMA_PROJECT_CREDENTIAL and PNEUMA_VERIFIED_BRIDGE.',
  '  init                         Enrol this project with new private state and credential paths',
  '  record [decision|work|commitment|conflict]  Select a source and record one statement',
  '  resume [json|counts]         Review the current project without inference',
  '  correct | complete | withdraw | erase      Select a current record to change',
  '  pilot [check|trial|history|json]  Review verified development events or repeat the local pilot',
  '  witness | recover            Save a new witness or check a restored copy against it',
  '  pair | approve | discard     Pair a client or review or discard its capture proposal',
  '  link                         Attach a clean tracked input to a current record',
  '  link-check                   Link an input requiring separate proof at this commit',
  '  status | changes | impact     Inspect this checkout without inference',
  '  find                         Search the current brief locally by exact terms',
  '  share-find                   Review matching items before one client read',
  '  share-review                 Include reviewed checkout facts with the selected excerpt',
  '  share | revoke               Select a single resume excerpt or revoke it',
  'These actions require a trusted terminal and PNEUMA_PROJECT_CLIENT.',
  'Witness operations use PNEUMA_PROJECT_WITNESS. Erase destroys only the selected live version.',
  'Local files and printed exports remain sensitive. No copies outside the vault are erased.',
].join('\n');

async function main([action = 'help', option, ...extra]) {
  if (extra.length || (option !== undefined && !['record', 'resume', 'pilot'].includes(action))) throw Error();
  if (action === 'resume' && ![undefined, 'json', 'counts'].includes(option)) throw Error();
  if (action === 'help' || action === '--help') return help;
  const options = { directory: process.cwd(), clientPath: process.env.PNEUMA_PROJECT_CLIENT, bridge: process.env.PNEUMA_VERIFIED_BRIDGE,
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
  if (action === 'pilot') {
    if (![undefined, 'json', 'check', 'trial', 'history'].includes(option)) throw Error();
    const { developmentSession } = await import('./src/developmentEvents.js');
    const report = await developmentSession(options, project, option);
    if (option === 'history') return JSON.stringify(report);
    if (report.receipt.outcome !== 'passed' || report.trial?.passed === false) process.exitCode = 2;
    if (option === 'trial') return JSON.stringify(report);
    const checkout = await inspectCheckout(options, project);
    if (option === 'json') return JSON.stringify({ ...report, checkout });
    const { receipt } = report;
    return [
      'Local capture and resume checks at ' + receipt.commit.slice(0, 12) + ' (committed files only)',
      receipt.outcome + ' ' + receipt.passed + '/' + receipt.total
        + ' · ' + new Date(receipt.at).toISOString() + (receipt.cached ? ' · previous check' : ' · new observation'),
      ...(receipt.outcome === 'unmatched' ? ['The installed test bundle differs from this commit. Refresh it before relying on checks.'] : []),
      sinceHandoff(project, checkout),
    ].join('\n');
  }
  if (action === 'witness') {
    await project.saveWitness(path);
    return 'New witness saved. Retain it separately from the backup.';
  }
  if (action === 'resume' || action === 'recover') {
    if (option === 'counts') {
      const { decisions, open, conflicts, omitted } = project.brief;
      const { invalid, duplicate, stale, budget } = omitted;
      return JSON.stringify({
        decisions: decisions.length, open: open.length, conflicts: conflicts.length,
        omitted: { invalid, duplicate, stale, budget },
      });
    }
    if (option === 'json') return JSON.stringify(project.brief);
    return sinceHandoff(project, await inspectCheckout(options, project));
  }
  const section = action.replace(/^project_/, '');
  if (['status', 'changes', 'impact'].includes(section)) {
    const result = await inspectCheckout(options, project);
    return JSON.stringify({ ['project_' + section]: result[section], observation: result.status.observation ?? 'checked', omitted: result.omitted, excluded: result.excluded });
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
    if (action === 'find') {
      const matches = await project.find(await ask('Search current brief:'));
      return JSON.stringify({ matches, conflicts: project.brief.conflicts, omitted: project.brief.omitted });
    }
    if (['pair', 'approve', 'discard', 'share', 'share-find', 'share-review', 'revoke'].includes(action)) {
      if (!terminal || option !== undefined || !options.clientPath) throw Error();
      const show = value => process.stderr.write(JSON.stringify(value, null, 2)
        .replace(/[\u007f-\uffff]/g, c => '\\u' + c.charCodeAt(0).toString(16).padStart(4, '0')) + '\n');
      show({ directory: options.directory, client: options.clientPath, commit: project.brief.commit });
      if (action === 'pair') {
        if (await ask('Type PAIR to create a private client file:') !== 'PAIR') throw Error();
        await pairClient(options, project);
        return 'Client paired. No excerpt shared.';
      }
      if (action === 'discard' || action === 'revoke') {
        await cancel(options, project, action === 'discard' ? 'proposal' : 'grant');
        return 'Pending request removed.';
      }
      if (action === 'approve') {
        return JSON.stringify(await approveProposal(options, project, async proposal => {
          show(proposal);
          return await ask('Type APPROVE followed by the proposal ID:') === 'APPROVE ' + proposal.proposalId;
        }));
      }
      const { decisions, open } = project.brief;
      const current = action === 'share-find'
        ? (await project.find(await ask('Search current brief:'))).filter(row => row.kind !== 'conflict')
        : [...decisions, ...open];
      if (!current.length) throw Error();
      current.forEach(({ kind, text, source }, i) => show({ number: i + 1, kind, text, source }));
      const selection = await ask('Item numbers for this client, separated by spaces:');
      if (!/^[1-9]\d*( +[1-9]\d*)*$/.test(selection)) throw Error();
      const ids = selection.split(/ +/).map(n => current[Number(n) - 1].recordId);
      await grantResume(options, project, ids, async body => {
        show(body);
        return await ask('Type SHARE to allow this client one read within ten minutes:') === 'SHARE';
      }, { includeCheckout: action === 'share-review' });
      return 'One excerpt ready. Revoke before use to cancel.';
    }
    if (action === 'record') {
      const kind = option ?? await ask('Choose decision, work, commitment or conflict:');
      return JSON.stringify(await project.change({ action, kind, ...await fields() }));
    }
    if (!['link', 'link-check', 'correct', 'complete', 'withdraw', 'erase'].includes(action)) throw Error();
    const { decisions, open, conflicts } = project.brief;
    const choices = [...decisions, ...open, ...conflicts];
    if (!choices.length) throw Error();
    if (terminal) choices.forEach((c, i) => process.stderr.write(
      (i + 1) + '. ' + c.kind + ' · ' + c.text + ' (' + c.source + ')\n'));
    const ref = await ask('Item number:');
    // Automation must name the exact version previously inspected.
    const item = terminal ? choices[Number(ref) - 1] : choices.find(c => c.recordId === ref);
    if (!item) throw Error();
    if (action === 'link' || action === 'link-check') {
      if (!terminal) throw Error();
      const path = await ask('Tracked input relative to the project folder:');
      const check = action === 'link-check' ? {
        repository: await ask('Repository on the independent report (owner/repository):'),
        job: await ask('CI job key:'), test: await ask('Exact test ID:'),
      } : undefined;
      await linkArtifact(options, project, item.recordId, { requiresCheck: Boolean(check), path, check });
      return 'Linked to this version only. Recheck after changes.';
    }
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
