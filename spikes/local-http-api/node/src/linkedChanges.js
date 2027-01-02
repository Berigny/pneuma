import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { constants } from 'node:fs';
import { lstat, open, readFile, realpath } from 'node:fs/promises';
import { delimiter, dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';

const commitId = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/u;
const segment = /^(?!\.{1,2}$)(?!\.git$)(?!(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$))[a-z0-9._-]{1,80}$/i;
const fileModes = new Set(['100644', '100755']);
const maxCommits = 256;
const maxBytes = 16n * 1024n * 1024n;
const hostEnvironment = new Set(['PATH', 'SYSTEMROOT', 'WINDIR', 'TEMP', 'TMP', 'TMPDIR']);

function unavailable() {
  return new Error('Linked evidence unavailable');
}

function safeArtifact(value) {
  return typeof value === 'string' && value.length <= 240 && value.split('/').every(part =>
    segment.test(part) && !part.endsWith('.'));
}

function below(root, path) {
  const part = relative(root, path);
  return !isAbsolute(part) && part !== '..' && !part.startsWith('..' + sep);
}

async function info(path) {
  try {
    return await lstat(path, { bigint: true });
  } catch (error) {
    if (error.code === 'ENOENT') return null;
    throw error;
  }
}

async function hostGit(root) {
  const path = Object.entries(process.env).find(([key]) => key.toUpperCase() === 'PATH')?.[1] ?? '';
  const name = process.platform === 'win32' ? 'git.exe' : 'git';
  for (const folder of path.split(delimiter)) {
    const entry = folder.replace(/^"(.*)"$/u, '$1');
    if (!isAbsolute(entry) || below(root, entry)) continue;
    try {
      const candidate = await realpath(join(entry, name));
      if (!below(root, candidate) && (await info(candidate))?.isFile()) return candidate;
    } catch { /* Continue looking in the host's executable search path. */ }
  }
  throw unavailable();
}

function runGit(executable, root) {
  const env = Object.fromEntries(Object.entries(process.env).filter(([key]) =>
    hostEnvironment.has(key.toUpperCase())));
  Object.assign(env, {
    GIT_CONFIG_NOSYSTEM: '1',
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_GRAFT_FILE: '/dev/null',
    GIT_ALLOW_PROTOCOL: '',
    GIT_NO_LAZY_FETCH: '1',
    GIT_TERMINAL_PROMPT: '0',
  });
  const deadline = Date.now() + 8000;
  return (args, { input = 'ignore', allowOne = false, batch } = {}) => new Promise((done, fail) => {
    const wait = Math.min(deadline - Date.now(), 5000);
    if (wait <= 0) { fail(unavailable()); return; }
    const child = spawn(executable, [
      '--no-optional-locks', '--no-replace-objects', '--no-lazy-fetch', '--literal-pathspecs',
      '-c', 'core.commitGraph=false', '-c', 'core.fsmonitor=false', '-C', root, ...args,
    ], { cwd: dirname(process.execPath), env, windowsHide: true, stdio: [batch ? 'pipe' : input, 'pipe', 'ignore'] });
    if (batch) {
      child.stdin.on('error', () => fail(unavailable()));
      child.stdin.end(batch);
    }
    const timer = setTimeout(() => { child.kill(); fail(unavailable()); }, wait);
    let bytes = 0;
    const chunks = [];
    child.stdout.on('data', chunk => {
      bytes += chunk.length;
      if (bytes > 65536) { child.kill(); fail(unavailable()); }
      else chunks.push(chunk);
    });
    child.once('error', () => { clearTimeout(timer); fail(unavailable()); });
    child.once('close', (code, signal) => {
      clearTimeout(timer);
      if (signal || (code !== 0 && !(allowOne && code === 1))) fail(unavailable());
      else done({ text: Buffer.concat(chunks).toString('utf8'), code });
    });
  });
}

const line = output => output.text.replace(/\r?\n$/u, '');

async function checkout(directory) {
  if (typeof directory !== 'string' || !directory || /[\r\n\0]/u.test(directory)) throw unavailable();
  const scope = resolve(directory);
  let root = scope;
  let marker;
  for (;;) {
    if (!(await info(root))?.isDirectory()) throw unavailable();
    marker = await info(join(root, '.git'));
    if (marker) {
      if (!marker.isFile() && !marker.isDirectory()) throw unavailable();
      break;
    }
    const parent = dirname(root);
    if (parent === root) throw unavailable();
    root = parent;
  }
  const canonical = await realpath(root);
  const folder = await realpath(scope);
  if (!below(canonical, folder)) throw unavailable();
  const git = runGit(await hostGit(canonical), canonical);
  const rows = line(await git([
    'rev-parse', '--path-format=absolute', '--show-toplevel', '--is-inside-work-tree',
    '--is-shallow-repository', '--absolute-git-dir', '--git-common-dir',
  ])).split(/\r?\n/u);
  const [reported, inside, shallow, gitPath, commonPath] = rows;
  if (rows.length !== 5 || inside !== 'true' || shallow !== 'false'
      || ![reported, gitPath, commonPath].every(isAbsolute) || await realpath(reported) !== canonical) {
    throw unavailable();
  }
  const gitDir = await realpath(gitPath);
  const common = await realpath(commonPath);
  const markerPath = join(canonical, '.git');
  if (marker.isDirectory()) {
    if (gitDir !== common || await realpath(markerPath) !== common) throw unavailable();
  } else {
    const registration = join(gitDir, 'gitdir');
    const registered = await info(registration);
    if (dirname(gitDir) !== join(common, 'worktrees') || !registered?.isFile()
        || registered.size > 4096n) throw unavailable();
    const backlink = (await readFile(registration, 'utf8')).replace(/\r?\n$/u, '');
    if (!backlink || /[\r\n\0]/u.test(backlink) || await realpath(resolve(gitDir, backlink)) !== markerPath) {
      throw unavailable();
    }
  }
  return { git, root: canonical, folder, gitDir };
}

function nulRows(text) {
  if (text === '') return [];
  if (!text.endsWith('\0')) throw unavailable();
  return text.slice(0, -1).split('\0');
}

function rowParts(row, path) {
  const tab = row.indexOf('\t');
  if (tab < 0 || row.slice(tab + 1) !== path) throw unavailable();
  return row.slice(0, tab).split(' ');
}

function checkedOid(value, width) {
  if (!commitId.test(value) || value.length !== width) throw unavailable();
  return value;
}

async function treeEntry(git, revision, path, width) {
  const rows = nulRows((await git(['ls-tree', '-z', '--full-tree', revision, '--', path])).text);
  if (!rows.length) return null;
  if (rows.length !== 1) throw unavailable();
  const [mode, type, oid, extra] = rowParts(rows[0], path);
  if (extra !== undefined) throw unavailable();
  return [mode, type, checkedOid(oid, width)];
}

async function blobAt(git, revision, path, width) {
  const entry = await treeEntry(git, revision, path, width);
  if (entry) {
    const [mode, type, oid] = entry;
    if (type !== 'blob' || !fileModes.has(mode)) throw unavailable();
    return [mode, oid];
  }
  // A missing file is distinct from a link or submodule standing in its path.
  const parts = path.split('/');
  for (let i = 1; i < parts.length; i++) {
    const parent = await treeEntry(git, revision, parts.slice(0, i).join('/'), width);
    if (!parent) break;
    if (parent[0] !== '040000' || parent[1] !== 'tree') throw unavailable();
  }
  return null;
}

async function indexAt(git, path, width) {
  const rows = nulRows((await git(['ls-files', '-v', '--stage', '-z', '--', path])).text);
  const stages = new Set();
  return rows.map(row => {
    const [flag, mode, oid, stage, extra] = rowParts(row, path);
    if (!/^[A-Za-z]$/u.test(flag) || !/^[0-3]$/u.test(stage) || extra !== undefined || stages.has(stage)) {
      throw unavailable();
    }
    stages.add(stage);
    return [flag, mode, checkedOid(oid, width), stage];
  });
}

const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const inode = stat => [String(stat.dev), String(stat.ino)];
const stamp = stat => [...inode(stat), String(stat.mode), String(stat.size), String(stat.mtimeNs), String(stat.ctimeNs)];

async function fileAt(root, parts) {
  let path = root;
  const parents = [];
  for (const part of parts) {
    const folder = await info(path);
    if (!folder) return { parents, file: null };
    if (!folder.isDirectory()) return { unsafe: true };
    parents.push(inode(folder));
    path = join(path, part);
  }
  const file = await info(path);
  if (file && (!file.isFile() || file.size > maxBytes)) return { unsafe: true };
  return { parents, file: file ? stamp(file) : null };
}

async function worktreeAt(git, root, parts, width, indexedMode) {
  const view = await fileAt(root, parts);
  if (!view.file) return view;
  const flags = constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0) | (constants.O_NONBLOCK ?? 0);
  const handle = await open(join(root, ...parts), flags);
  try {
    const stat = await handle.stat({ bigint: true });
    if (!stat.isFile() || !same(stamp(stat), view.file) || !same(await fileAt(root, parts), view)) {
      throw unavailable();
    }
    // Git hashes the checked open handle. No bytes enter JavaScript and no
    // attributes, conversion filters or repository-selected commands run.
    const oid = checkedOid(line(await git(['hash-object', '--no-filters', '--stdin'], { input: handle.fd })), width);
    if (!same(stamp(await handle.stat({ bigint: true })), view.file)
        || !same(await fileAt(root, parts), view)) throw unavailable();
    const mode = process.platform === 'win32' ? indexedMode ?? '100644'
      : ((stat.mode & 0o100n) === 0n ? '100644' : '100755');
    return { ...view, blob: [mode, oid] };
  } finally {
    await handle.close();
  }
}

// A unique surviving blob is only a possible move. Never read a candidate
// path or transfer the binding. Multiple copies require disambiguation.
async function missingInput(git, source, current, scope, before) {
  const count = async revision => {
    const result = await git(['ls-tree', '-r', '--format=%(objectname)', revision, '--', scope || '.']);
    return result.text.split('\n').filter(id => id === before[1]).length;
  };
  const surviving = await count(current);
  if (!surviving) return 'removed';
  return surviving === 1 && await count(source) === 1 ? 'moved' : 'ambiguous';
}

async function historyKind(git, source, current, path, before, after, width, scope) {
  if (source === current) return 'unchanged';
  const ancestry = await git(['merge-base', '--is-ancestor', source, current], { allowOne: true });
  if (ancestry.code === 1) return 'diverged';
  if (!after) return missingInput(git, source, current, scope, before);
  if (!same(before, after)) return 'changed';
  const revisions = line(await git(['rev-list', '--max-count=' + (maxCommits + 1), source + '..' + current]))
    .split(/\r?\n/u);
  if (revisions.length > maxCommits || revisions[0] !== current) throw unavailable();
  const prior = revisions.slice(1).map(id => checkedOid(id, width));
  if (!prior.length) return 'unchanged';
  if (/[\r\n\0]/u.test(path)) throw unavailable();
  // Compare modes as well as object ids across every reachable parent,
  // including the side of a merge. Never ask Git for blob contents.
  const batch = prior.map(id => id + ':' + path + '\n').join('');
  const result = await git(['cat-file', '--batch-check=%(objectname) %(objecttype) %(objectmode)'], { batch });
  const entries = line(result).split(/\r?\n/u);
  if (entries.length !== prior.length) throw unavailable();
  for (const [i, revision] of prior.entries()) {
    if (entries[i] === after[1] + ' blob ' + after[0]) continue;
    // Recheck exceptions, including missing paths, with the strict tree reader.
    const entry = await blobAt(git, revision, path, width);
    if (!same(entry, after)) {
      if (entry && line(await git(['cat-file', '-t', entry[1]])) !== 'blob') throw unavailable();
      return 'restored';
    }
  }
  return 'unchanged';
}

/** Observe one explicitly linked artifact in the enrolled checkout. */
export async function linkedChange(directory, sourceCommit, currentCommit, artifact) {
  const valid = [sourceCommit, currentCommit].every(value => typeof value === 'string' && commitId.test(value))
    && sourceCommit.length === currentCommit.length && safeArtifact(artifact);
  const binding = valid ? [sourceCommit, currentCommit, artifact] : [];
  const result = (kind, dirty, evidence = []) => ({
    kind, dirty,
    digest: createHash('sha256').update(JSON.stringify(['linked-change/1', binding, kind, dirty, evidence])).digest('hex'),
  });
  if (!valid) return result('unknown', false);

  let observed = [];
  let dirty = false;
  try {
    const { git, root, folder, gitDir } = await checkout(directory);
    const width = currentCommit.length;
    const atCurrent = async () => {
      const [shallow, head] = line(await git([
        'rev-parse', '--is-shallow-repository', '--verify', 'HEAD',
      ])).split(/\r?\n/u);
      return shallow === 'false' && head === currentCommit;
    };
    const [isCurrent, type] = await Promise.all([atCurrent(), git(['cat-file', '-t', currentCommit])]);
    if (!isCurrent || line(type) !== 'commit') throw unavailable();
    const path = [...relative(root, folder).split(sep).filter(Boolean), artifact].join('/');
    const [after, stages] = await Promise.all([blobAt(git, currentCommit, path, width), indexAt(git, path, width)]);
    if (after && line(await git(['cat-file', '-t', after[1]])) !== 'blob') throw unavailable();
    const current = stages.find(stage => stage[3] === '0');
    const indexed = current ? current.slice(1, 3) : null;
    const unmerged = stages.some(stage => stage[3] !== '0');
    const parts = path.split('/');
    const working = await worktreeAt(git, root, parts, width, indexed?.[0]);
    dirty = unmerged || working.unsafe === true || !same(indexed, after) || !same(working.blob ?? null, indexed);
    observed = [root, gitDir, path, after, stages, working];
    const { blob, ...worktreeView } = working;
    if (sourceCommit !== currentCommit && line(await git(['cat-file', '-t', sourceCommit])) !== 'commit') {
      throw unavailable();
    }
    const before = sourceCommit === currentCommit ? after : await blobAt(git, sourceCommit, path, width);
    if (before && before[1] !== after?.[1] && line(await git(['cat-file', '-t', before[1]])) !== 'blob') {
      throw unavailable();
    }
    observed.push(before);
    let kind;
    if (unmerged) kind = 'ambiguous';
    else if (!before || working.unsafe || (indexed && !fileModes.has(indexed[0]))
        || (current?.[0].toUpperCase() === 'S' && !working.file)) kind = 'unknown';
    else kind = await historyKind(git, sourceCommit, currentCommit, path, before, after, width,
      relative(root, folder).split(sep).join('/'));
    if (!await atCurrent() || !same(stages, await indexAt(git, path, width))
        || !same(worktreeView, await fileAt(root, parts))) return result('unknown', dirty, observed);
    return result(kind, dirty, observed);
  } catch {
    return result('unknown', dirty, observed);
  }
}
