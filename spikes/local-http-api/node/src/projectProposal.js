import { requireFreshChecks } from './projectChecks.js';
import { checkoutSnapshot } from './checkoutReview.js';
// Host-side review for a single paired stdio client. The server cannot mint
// releases or accept a proposed write over MCP. Temporary files are separate
// from the immutable log. Never put project values or credentials in argv.
import { createHmac, createCipheriv, createDecipheriv, randomBytes } from 'node:crypto';
import { lstatSync, readFileSync, renameSync, unlinkSync } from 'node:fs';
import { unlockHost, readPrivate, writeNew, parentDirectory } from './projectAccess.js';
import { outside } from './projectHost.js';
import { prepareCapture } from './projectCapture.js';
import { sourceReference } from './projectResume.js';

const refuse = () => { throw new Error('Review the current project and paired client.'); };
const lifetime = 10 * 60 * 1000;
const size = 16384;
const derive = (secret, label) => createHmac('sha256', Buffer.from(secret, 'hex'))
  .update('project-mcp/1\0' + label).digest();

export async function pairClient(options, project) {
  const { clientPath, stateDir, credentialPath } = options;
  await outside(clientPath, stateDir);
  await parentDirectory(clientPath);
  const access = await unlockHost(stateDir, credentialPath);
  // Never create the marker reserved for a vault write in progress.
  if (clientPath.toLowerCase() === (credentialPath + '.position.pending').toLowerCase()) refuse();
  const nonce = randomBytes(32).toString('hex');
  await project.guard();
  await writeNew(clientPath, nonce + derive(access.sessionId, JSON.stringify([clientPath, nonce])).toString('hex'));
}

async function channel(options, project, kind) {
  const { stateDir, credentialPath, clientPath } = options;
  const access = await unlockHost(stateDir, credentialPath);
  await outside(clientPath, stateDir);
  await parentDirectory(clientPath);
  const { data } = await readPrivate(clientPath, 128);
  const client = data.toString('latin1');
  if (!/^[0-9a-f]{128}$/.test(client) || client.slice(64) !==
      derive(access.sessionId, JSON.stringify([clientPath, client.slice(0, 64)])).toString('hex')) refuse();
  const recipient = derive(access.sessionId, client).toString('hex');
  const key = derive(access.sessionId, kind + '/' + recipient);
  const file = credentialPath + '.' + recipient + '.' + kind;
  const binding = JSON.stringify([project.authority, project.brief.commit, project.position, kind, recipient]);
  const verify = async () => {
    await access.check();
    await project.guard();
    if (!(await readPrivate(clientPath, 128)).data.equals(data)) refuse();
  };
  return { file, key, binding, verify };
}

async function stage(box, payload) {
  const iv = randomBytes(12);
  const cipher = createCipheriv('aes-256-gcm', box.key, iv);
  cipher.setAAD(Buffer.from(box.binding));
  const expires = Date.now() + lifetime;
  const content = cipher.update(JSON.stringify({ expires, ...payload }), 'utf8');
  const sealed = Buffer.concat([iv, content, cipher.final(), cipher.getAuthTag()]);
  if (sealed.length > size) refuse();
  await box.verify();
  await writeNew(box.file, sealed);
}

function open(box, data) {
  const decipher = createDecipheriv('aes-256-gcm', box.key, data.subarray(0, 12));
  decipher.setAAD(Buffer.from(box.binding));
  decipher.setAuthTag(data.subarray(-16));
  const value = JSON.parse(Buffer.concat([decipher.update(data.subarray(12, -16)), decipher.final()]).toString('utf8'));
  if (!Number.isSafeInteger(value.expires) || value.expires <= Date.now()) refuse();
  return value;
}

// Claim once before publication or release. A competing removal or replacement
// cannot silently substitute a different envelope for the one just reviewed.
function consume(box, data) {
  const file = box.file + '.' + randomBytes(16).toString('hex');
  renameSync(box.file, file);
  try {
    const st = lstatSync(file);
    if (!st.isFile() || st.nlink !== 1 || st.size !== data.length || !readFileSync(file).equals(data)) refuse();
  } finally {
    unlinkSync(file);
  }
}

export async function cancel(options, project, kind) {
  if (!['grant', 'proposal'].includes(kind)) refuse();
  const box = await channel(options, project, kind);
  const { data } = await readPrivate(box.file, size);
  await box.verify();
  consume(box, data);
}

export async function stageProposal(options, project, input) {
  const edit = { ...input, action: 'record' };
  prepareCapture(edit, [], project.brief.commit);
  if (!sourceReference(edit.source)) refuse();
  const proposalId = randomBytes(16).toString('hex');
  await stage(await channel(options, project, 'proposal'), { proposalId, edit });
  return { proposalId };
}

// Only an explicit, trusted local owner action supplies review().
export async function approveProposal(options, project, review) {
  const box = await channel(options, project, 'proposal');
  const { data } = await readPrivate(box.file, size);
  const { proposalId, edit } = open(box, data);
  if (edit.action !== 'record') refuse();
  await box.verify();
  if (await review({ proposalId, commit: project.brief.commit, ...edit }) !== true) refuse();
  await box.verify();
  open(box, data);
  consume(box, data);
  return project.change(edit);
}

function packet(project, ids) {
  const { decisions, open, conflicts, omitted } = project.brief;
  if (conflicts.length || Object.values(omitted).some(Boolean) ||
      !Array.isArray(ids) || !ids.length || new Set(ids).size !== ids.length) refuse();
  const rows = ids.map(id => {
    const row = [...decisions, ...open].find(item => item.recordId === id);
    if (!row) refuse();
    const { recordId, sourceId, commit, kind, text, source } = row;
    return { recordId, sourceId, commit, kind, text, source };
  });
  return { version: 'project-excerpt/1', sourceStatus: 'owner-declaration', scope: 'selection', rows };
}

async function selection(options, project, ids, includeCheckout) {
  const body = packet(project, ids);
  const { fingerprint, status, changes, impact } = await checkoutSnapshot(options, project, body.rows);
  if (includeCheckout) {
    const { commit, staged, unstaged, untracked } = status;
    body.project_status = { commit, staged, unstaged, untracked };
    body.project_changes = changes;
    body.project_impact = impact;
  } else if (impact.some(row => row.requiredCheck || (row.reason !== 'unlinked' && row.state !== 'unchanged'))) refuse();
  return { body, fingerprint, impact };
}

export async function grantResume(options, project, ids, review, { includeCheckout = false } = {}) {
  const box = await channel(options, project, 'grant');
  if (typeof includeCheckout !== 'boolean') refuse();
  const { body, fingerprint } = await selection(options, project, [...ids], includeCheckout);
  const bytes = Buffer.byteLength(JSON.stringify(body));
  if (bytes > 8192 || await review(structuredClone(body)) !== true) refuse();
  const selected = body.rows.map(row => row.recordId);
  if ((await selection(options, project, selected, includeCheckout)).fingerprint !== fingerprint) refuse();
  await stage(box, { purpose: 'resume', ids: selected, bytes, fingerprint, includeCheckout,
    digest: derive(box.key, JSON.stringify(body)).toString('hex') });
}

export async function resumeForHost(options, project) {
  const box = await channel(options, project, 'grant');
  const { data } = await readPrivate(box.file, size);
  const { ids, purpose, bytes, digest, fingerprint, includeCheckout } = open(box, data);
  const current = await selection(options, project, ids, includeCheckout);
  if (purpose !== 'resume' || current.fingerprint !== fingerprint
      || derive(box.key, JSON.stringify(current.body)).toString('hex') !== digest ||
      bytes !== Buffer.byteLength(JSON.stringify(current.body)) || bytes > 8192) refuse();
  await box.verify();
  open(box, data);
  requireFreshChecks(current.impact);
  consume(box, data);
  return current.body;
}
