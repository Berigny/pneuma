// Host-only API. No tool may choose the directory, credentials, recipient,
// task grant or executable. Private project data travels on inherited pipes.
import { closeSync, fsyncSync, lstatSync, openSync, readFileSync, renameSync, unlinkSync, writeFileSync } from 'node:fs';
import { isDeepStrictEqual } from 'node:util';
import { spawnSync } from 'node:child_process';
import { dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';
import { lstat, realpath } from 'node:fs/promises';
import { bindProject, resolveProject } from './projectBinding.js';
import { enrollHost, unlockHost } from './projectAccess.js';
import { prepareCapture, decodeItems } from './projectCapture.js';
import { projectBrief, projectMarkdown, sourceReference } from './projectResume.js';
import { requireFreshChecks } from './projectChecks.js';
import { runProjectWorker } from './projectSwitch.js';

const fail = () => { throw new Error('Project unavailable or changed. Check access and resume again.'); };
const inside = (parent, child) => {
  const part = relative(parent, child);
  return !isAbsolute(part) && part !== '..' && !part.startsWith('..' + sep);
};

// Before creating any files, also reject other checkouts and paths via links.
export async function outside(path, stateDir) {
  if (!isAbsolute(path) || path !== resolve(path) || (stateDir && inside(stateDir, path))) fail();
  let parent = dirname(path);
  if (relative(parent, await realpath(parent))) fail();
  for (;;) {
    for (const name of ['.git', 'HEAD']) {
      try {
        await lstat(join(parent, name));
        fail();
      } catch (e) {
        if (e.code !== 'ENOENT') fail();
      }
    }
    if (parent === dirname(parent)) break;
    parent = dirname(parent);
  }
}

async function config(options) {
  const { directory, stateDir, credentialPath, bridge } = options;
  if (![directory, stateDir, credentialPath, bridge].every(p => typeof p === 'string' && isAbsolute(p))) fail();
  await outside(stateDir);
  await outside(credentialPath, stateDir);
  const checkpoint = credentialPath + '.position';
  if (inside(stateDir, checkpoint) || inside(stateDir, checkpoint + '.pending') || !(await lstat(bridge)).isFile()) fail();
  return Object.freeze({ directory, stateDir, credentialPath, bridge, checkpoint });
}

function exchange({ bridge, stateDir }, session, command) {
  const env = Object.fromEntries(Object.entries(process.env)
    .filter(([k]) => ['SYSTEMROOT', 'WINDIR', 'TEMP', 'TMP', 'TMPDIR'].includes(k.toUpperCase())));
  const result = spawnSync(bridge, ['--project-stdio', '--vault', join(stateDir, 'vault'),
    '--keys', join(stateDir, 'keys')], {
    input: JSON.stringify({ session, command }), encoding: 'utf8', windowsHide: true,
    env, cwd: dirname(bridge), timeout: 60000, maxBuffer: 8 * 1024 * 1024,
  });
  // A lost acknowledgement is uncertain. Never retry a mutation.
  if (result.error || result.status !== 0) fail();
  return JSON.parse(result.stdout);
}

// Separate trusted host state. A rollback of the vault alone must not
// resurrect withdrawn data. An interrupted mutation leaves either the old
// matching boundary, a pending file, or the new boundary. Refuse uncertainty.
function checkPosition(host, position, writing = false) {
  const path = host.checkpoint;
  const st = lstatSync(path);
  if (!st.isFile() || st.nlink !== 1 || st.size > 256 ||
      (process.platform !== 'win32' && (st.uid !== process.geteuid() || (st.mode & 0o077))) ||
      readFileSync(path, 'utf8') !== position ||
      (!writing && lstatSync(path + '.pending', { throwIfNoEntry: false }))) fail();
}

function advance(host, send, command, previous) {
  const path = host.checkpoint;
  const pending = path + '.pending';
  const fd = openSync(pending, 'wx', 0o600);
  let publish = false;
  let unchanged = true;
  try {
    if (previous) checkPosition(host, previous, true);
    else if (lstatSync(path, { throwIfNoEntry: false })) fail();
    unchanged = false;
    let ack;
    try {
      ack = send(command);
      if (!(previous ? ack.applied : ack.created)) fail();
    } catch (error) {
      if (previous) unchanged = send({ action: 'read' }).position === previous;
      throw error;
    }
    // Older bridges and erasure require a fresh read. Never retry a write.
    const next = Object.hasOwn(ack, 'next') ? ack.next : send({ action: 'read' });
    if (next?.version !== 'project-vault/1' || typeof next.position !== 'string' || !next.position
        || Buffer.byteLength(next.position) > 256 || next.position === previous) fail();
    decodeItems(next.anchors);
    writeFileSync(fd, next.position);
    fsyncSync(fd);
    publish = true;
  } finally {
    closeSync(fd);
    if (publish) renameSync(pending, path);
    else if (unchanged) unlinkSync(pending);
  }
}

export async function enrollProject(options) {
  const host = await config(options);
  const { binding } = await bindProject(host.directory);
  const access = await enrollHost(host.stateDir, host.credentialPath, binding);
  await resolveProject(host.directory, access.binding);
  await access.check();
  advance(host, command => exchange(host, access.sessionId, command), { action: 'init' });
}

export async function openProject(options, { maxBytes = 8192, witness } = {}) {
  if (!Number.isSafeInteger(maxBytes) || maxBytes < 512 || maxBytes > 65536) fail();
  const host = await config(options);
  const access = await unlockHost(host.stateDir, host.credentialPath);
  const project = await resolveProject(host.directory, access.binding);
  const { commit } = project;
  const checkHost = async () => {
    if ((await resolveProject(host.directory, access.binding)).commit !== commit) fail();
    await access.check();
  };
  if (witness !== undefined) {
    await outside(witness, host.stateDir);
    if (!(await lstat(witness)).isFile()) fail();
  }
  await access.check();
  const send = command => exchange(host, access.sessionId, command);
  const read = send(witness === undefined ? { action: 'read' } : { action: 'recover', path: witness });
  const { position, instanceId, sponsorId } = read;
  if (read.version !== 'project-vault/1' || !position || !instanceId || !sponsorId) fail();
  checkPosition(host, position);
  const items = decodeItems(read.anchors);
  const staleIds = [];
  const ancestry = new Map([[commit, true]]);
  for (const item of items) {
    if (!ancestry.has(item.commit)) ancestry.set(item.commit, await project.isAncestor(item.commit));
    if (!ancestry.get(item.commit)) staleIds.push(item.id);
  }
  const brief = projectBrief(items, { commit, staleIds, maxBytes });
  const visible = [...brief.decisions, ...brief.open, ...brief.conflicts];
  await checkHost();
  checkPosition(host, position);
  const guard = async () => {
    await checkHost();
    if (send({ action: 'read' }).position !== position) fail();
    checkPosition(host, position);
  };
  const current = id => items.find(item => item.id === id && visible.some(v => v.id === id)) ?? fail();
  const apply = async command => {
    await checkHost();
    checkPosition(host, position);
    if (command.action === 'witness') {
      if (send(command).applied !== true) fail();
    } else {
      advance(host, send, command, position);
    }
  };
  return Object.freeze({
    // The caller gets copies, never a mutable reference to the release set.
    brief: structuredClone(brief),
    async find(query) {
      if (typeof query !== 'string' || !query.trim() || Buffer.byteLength(query) > 2048) fail();
      await checkHost();
      checkPosition(host, position);
      const found = send({ action: 'find', position, query });
      if (found.position !== position || !Array.isArray(found.ids) ||
          new Set(found.ids).size !== found.ids.length) fail();
      await guard();
      const allowed = new Map(visible.map(row => [row.recordId, row]));
      return structuredClone(found.ids.filter(id => allowed.has(id)).map(id => allowed.get(id)));
    },
    markdown: () => projectMarkdown(brief, maxBytes),
    authority: Object.freeze({ instanceId, sponsorId }),
    position,
    guard,
    async change(input) {
      if (input?.action !== 'record') current(input?.id);
      const edit = prepareCapture(input, items, commit);
      if (edit.value !== undefined && !sourceReference(input.source)) fail();
      await apply({ ...edit, action: 'change', position });
      return { id: edit.key, operation: edit.operation };
    },
    async erase(id) {
      await apply({ action: 'erase', position, record: current(id).recordId });
    },
    async saveWitness(path) {
      await outside(path, host.stateDir);
      await apply({ action: 'witness', path, position });
    },
    async infer({ router, grant, task, checkGrant }) {
      if (typeof checkGrant !== 'function' || grant?.instanceId !== instanceId || grant.sponsorId !== sponsorId ||
          items.some(item => item.kind === 'conflict') || Object.values(brief.omitted).some(Boolean)) fail();
      const pinned = structuredClone(grant);
      const { checkoutSnapshot } = await import('./checkoutReview.js');
      const selected = visible.filter(row => pinned.sources?.some(source => source.recordId === row.recordId));
      let reviewed;
      const currentRelease = async () => {
        if (await checkGrant(structuredClone(pinned)) !== true) fail();
        const snapshot = await checkoutSnapshot(host, { brief, guard }, selected);
        if (snapshot.impact.some(row => row.requiredCheck || (row.reason !== 'unlinked' && row.state !== 'unchanged'))
          || (reviewed && reviewed !== snapshot.fingerprint)) fail();
        reviewed = snapshot.fingerprint;
        if (!isDeepStrictEqual(grant, pinned) || await checkGrant(structuredClone(pinned)) !== true) fail();
        requireFreshChecks(snapshot.impact);
      };
      await currentRelease();
      return runProjectWorker({ router, grant, task, items: visible, guard: currentRelease });
    },
  });
}
