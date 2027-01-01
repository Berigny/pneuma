import { createHash, createHmac, randomBytes, timingSafeEqual } from 'node:crypto';
import { constants } from 'node:fs';
import { lstat, mkdir, open, realpath } from 'node:fs/promises';
import { dirname, isAbsolute, join, normalize, parse, relative, sep } from 'node:path';

const STATE_FILE = 'project-host.json';
const MAX_STATE = 64 * 1024;
const CREDENTIAL_BYTES = 130;
const WINDOWS = process.platform === 'win32';
const READ_FLAGS = constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0) | (constants.O_NONBLOCK ?? 0);
const STAT = { bigint: true };

function refused() {
  return new Error('Project host access refused.');
}

function requireCheck(condition) {
  if (!condition) throw refused();
}

function localPath(input) {
  requireCheck(typeof input === 'string' && isAbsolute(input) && !input.includes('\0'));
  const inputParts = WINDOWS ? input.split(/[\\/]/) : input.split(sep);
  requireCheck(!inputParts.includes('.') && !inputParts.includes('..'));
  const path = normalize(input);
  requireCheck(path !== parse(path).root && !path.endsWith(sep));
  if (WINDOWS) {
    requireCheck(/^[a-z]:\\$/i.test(parse(path).root));
    const components = path.slice(3).split(sep);
    requireCheck(components.every(part => !/[:*?"<>|\x00-\x1f]|[. ]$/u.test(part)
      && !/^(?:con|conin\$|conout\$|prn|aux|nul|com[0-9¹²³]|lpt[0-9¹²³])(?:\.|$)/iu.test(part)));
  }
  return path;
}

function pathKey(path) {
  return WINDOWS ? path.toLowerCase() : path;
}

function locations(stateDir, credentialPath) {
  const state = localPath(stateDir);
  const credential = localPath(credentialPath);
  const separation = relative(pathKey(state), pathKey(credential));
  requireCheck(separation === '..' || separation.startsWith('..' + sep) || isAbsolute(separation));
  return { state, credential, metadata: join(state, STATE_FILE) };
}

function sameEntry(left, right) {
  return left.dev === right.dev && left.ino === right.ino && left.mode === right.mode
    && left.uid === right.uid && left.gid === right.gid;
}

function sameFile(left, right) {
  return sameEntry(left, right) && left.nlink === right.nlink && left.size === right.size
    && left.mtimeNs === right.mtimeNs && left.ctimeNs === right.ctimeNs;
}

function privateEntry(stat, permissions) {
  // Node reports Windows mode bits, but cannot verify Windows access-control lists.
  if (!WINDOWS) requireCheck(stat.uid === BigInt(process.geteuid()) && (stat.mode & 0o7777n) === permissions);
}

async function existingEntry(path) {
  try {
    return await lstat(path, STAT);
  } catch (error) {
    if (error.code === 'ENOENT') return null;
    throw error;
  }
}

export async function parentDirectory(path) {
  localPath(path);
  const parent = dirname(path);
  requireCheck(pathKey(await realpath(parent)) === pathKey(parent));
  const stat = await lstat(parent, STAT);
  requireCheck(stat.isDirectory());
  if (!WINDOWS) {
    // A sticky system temporary directory also protects the owner's new entry.
    requireCheck(stat.uid === 0n || stat.uid === BigInt(process.geteuid()));
    requireCheck((stat.mode & 0o022n) === 0n || (stat.mode & 0o1000n) !== 0n);
  }
  return stat;
}

async function stateDirectory(path) {
  const stat = await lstat(path, STAT);
  requireCheck(stat.isDirectory() && pathKey(await realpath(path)) === pathKey(path));
  privateEntry(stat, 0o700n);
  return stat;
}

function privateFile(stat) {
  requireCheck(stat.isFile() && stat.nlink === 1n);
  privateEntry(stat, 0o600n);
}

export async function readPrivate(path, limit) {
  const named = await lstat(path, STAT);
  privateFile(named);
  requireCheck(named.size <= BigInt(limit));
  const file = await open(path, READ_FLAGS);
  try {
    const before = await file.stat(STAT);
    requireCheck(sameFile(named, before));
    const data = Buffer.alloc(limit + 1);
    let offset = 0;
    while (offset < data.length) {
      const { bytesRead } = await file.read(data, offset, data.length - offset, offset);
      if (bytesRead === 0) break;
      offset += bytesRead;
    }
    requireCheck(offset <= limit && BigInt(offset) === before.size);
    requireCheck(sameFile(before, await file.stat(STAT)) && sameFile(before, await lstat(path, STAT)));
    return { data: data.subarray(0, offset), stat: before };
  } finally {
    await file.close();
  }
}

export async function writeNew(path, data) {
  const file = await open(path, 'wx', 0o600);
  try {
    privateFile(await file.stat(STAT));
    await file.writeFile(data);
    await file.sync();
  } finally {
    await file.close();
  }
}

function bindingObject(value) {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    && [Object.prototype, null].includes(Object.getPrototypeOf(value));
}

function jsonValue(_key, value) {
  requireCheck(value === null || typeof value === 'string' || typeof value === 'boolean'
    || (typeof value === 'number' && Number.isFinite(value)) || Array.isArray(value) || bindingObject(value));
  return value;
}

function credentialDigest(key) {
  return createHash('sha256').update('project-host/key/1\0').update(key).digest('hex');
}

function proof(key, data) {
  return createHmac('sha256', key).update('project-host/1\0').update(data).digest();
}

function freezeJson(value) {
  if (value !== null && typeof value === 'object') {
    for (const child of Object.values(value)) freezeJson(child);
    Object.freeze(value);
  }
  return value;
}

function verify(metadata, credential) {
  const match = /^([a-f0-9]{64}):([a-f0-9]{64})\n$/.exec(credential.toString('latin1'));
  requireCheck(credential.length === CREDENTIAL_BYTES && match);
  const key = Buffer.from(match[1], 'hex');
  const expected = Buffer.from(match[2], 'hex');
  requireCheck(timingSafeEqual(proof(key, metadata), expected));
  const state = JSON.parse(metadata.toString('utf8'));
  requireCheck(state.version === 1 && bindingObject(state.binding)
    && /^[a-f0-9]{64}$/.test(state.nonce) && state.credentialDigest === credentialDigest(key));
  // The state bytes bind the enrolled nonce and project to this private capability.
  const sessionId = createHmac('sha256', key).update('project-host/session/1\0').update(metadata).digest('hex');
  return { binding: state.binding, sessionId };
}

async function inspect(paths) {
  const [stateParent, credentialParent] = await Promise.all([
    parentDirectory(paths.state), parentDirectory(paths.credential),
  ]);
  const directory = await stateDirectory(paths.state);
  const [metadata, credential] = await Promise.all([
    readPrivate(paths.metadata, MAX_STATE), readPrivate(paths.credential, CREDENTIAL_BYTES),
  ]);
  requireCheck(sameEntry(directory, await stateDirectory(paths.state))
    && sameEntry(stateParent, await parentDirectory(paths.state))
    && sameEntry(credentialParent, await parentDirectory(paths.credential)));
  return { directory, stateParent, credentialParent, metadata, credential };
}

async function accessFor(paths) {
  const { metadata, credential, ...pinned } = await inspect(paths);
  const { binding, sessionId } = verify(metadata.data, credential.data);
  const credentialStat = credential.stat;
  const credentialHash = createHash('sha256').update(credential.data).digest();
  let revoked = false;
  return Object.freeze({
    binding: freezeJson(binding),
    sessionId,
    async check() {
      try {
        requireCheck(!revoked);
        const current = await inspect(paths);
        requireCheck(!revoked && sameEntry(pinned.directory, current.directory)
          && sameEntry(pinned.stateParent, current.stateParent)
          && sameEntry(pinned.credentialParent, current.credentialParent)
          && sameFile(metadata.stat, current.metadata.stat)
          && sameFile(credentialStat, current.credential.stat)
          && metadata.data.equals(current.metadata.data)
          && timingSafeEqual(credentialHash, createHash('sha256').update(current.credential.data).digest()));
      } catch {
        revoked = true;
        throw refused();
      }
    },
  });
}

/** The trusted host supplies separate local paths outside the repository. */
export async function enrollHost(stateDir, credentialPath, binding) {
  try {
    const paths = locations(stateDir, credentialPath);
    requireCheck(bindingObject(binding));
    const nonce = randomBytes(32).toString('hex');
    const key = randomBytes(32);
    const state = { version: 1, binding, nonce, credentialDigest: credentialDigest(key) };
    const metadata = Buffer.from(JSON.stringify(state, jsonValue));
    requireCheck(metadata.length <= MAX_STATE);
    const credential = key.toString('hex') + ':' + proof(key, metadata).toString('hex') + '\n';
    verify(metadata, Buffer.from(credential));
    const stateParent = await parentDirectory(paths.state);
    const credentialParent = await parentDirectory(paths.credential);
    requireCheck(!await existingEntry(paths.credential));
    await mkdir(paths.state, { mode: 0o700 });
    const directory = await stateDirectory(paths.state);
    requireCheck(sameEntry(stateParent, await parentDirectory(paths.state)));
    await writeNew(paths.metadata, metadata);
    requireCheck(sameEntry(directory, await stateDirectory(paths.state))
      && sameEntry(credentialParent, await parentDirectory(paths.credential)));
    await writeNew(paths.credential, credential);
    return await accessFor(paths);
  } catch {
    throw refused();
  }
}

export async function unlockHost(stateDir, credentialPath) {
  try {
    return await accessFor(locations(stateDir, credentialPath));
  } catch {
    throw refused();
  }
}
