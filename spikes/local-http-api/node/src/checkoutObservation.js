import { execFile } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFile, lstat, mkdir, mkdtemp, realpath, rm, stat, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';
import { promisify } from 'node:util';

const run = promisify(execFile);
const commitId = /^(?:[a-f0-9]{40}|[a-f0-9]{64})$/u;
const environment = new Set(['PATH', 'SYSTEMROOT', 'WINDIR', 'TEMP', 'TMP', 'TMPDIR']);
const decoder = new TextDecoder('utf-8', { fatal: true });
const maxOutput = 1024 * 1024;
const maxChanges = 2048;

function refuse() {
  return new Error('Checkout observation could not be verified');
}

async function git(where, args, trustedEnv = {}) {
  const env = Object.fromEntries(
    Object.entries(process.env).filter(([name]) => environment.has(name.toUpperCase())),
  );
  Object.assign(env, {
    GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null', GIT_ATTR_NOSYSTEM: '1',
    GIT_GRAFT_FILE: '/dev/null', GIT_NO_LAZY_FETCH: '1', GIT_ALLOW_PROTOCOL: '',
    GIT_TERMINAL_PROMPT: '0', LC_ALL: 'C',
    ...trustedEnv,
  });
  const { stdout } = await run(process.platform === 'win32' ? 'git.exe' : 'git', [
    '--no-optional-locks', '--no-replace-objects', '--literal-pathspecs',
    '-c', 'core.fsmonitor=false', '-c', 'core.hooksPath=/dev/null',
    '-c', 'core.commitGraph=false', '-c', 'core.untrackedCache=false',
    '-c', 'core.excludesFile=/dev/null', '-c', 'core.attributesFile=/dev/null',
    '-C', where, ...args,
  ], {
    cwd: dirname(process.execPath), env, encoding: 'buffer',
    timeout: 8000, maxBuffer: maxOutput, windowsHide: true,
  });
  return decoder.decode(stdout);
}

const line = text => text.replace(/\r?\n$/, '');

function records(text) {
  if (text === '') return [];
  if (!text.endsWith('\0')) throw refuse();
  return text.slice(0, -1).split('\0');
}

function opaque(parts) {
  return 'sha256:' + createHash('sha256').update(JSON.stringify(parts)).digest('hex');
}

async function directoryIdentity(path) {
  const info = await stat(path, { bigint: true });
  if (!info.isDirectory() || info.ino <= 0n) throw refuse();
  return [path, String(info.dev), String(info.ino)];
}

async function locate(directory, commit) {
  let input = resolve(directory);
  const actual = await realpath(input);
  const output = line(await git(actual, [
    'rev-parse', '--path-format=absolute', '--show-toplevel', '--git-common-dir', '--absolute-git-dir',
    '--is-inside-work-tree', '--verify', 'HEAD',
  ])).split(/\r?\n/);
  const [rootPath, commonPath, gitPath, inside, head] = output;
  if (output.length !== 5 || inside !== 'true' || head !== commit
      || !output.slice(0, 3).every(path => isAbsolute(path) && !/[\0\r\n]/u.test(path))) throw refuse();
  const [root, common, gitDir] = await Promise.all([rootPath, commonPath, gitPath].map(path => realpath(path)));
  const folder = relative(root, actual);
  if (isAbsolute(folder) || folder.split(sep).includes('..') || resolve(root, folder) !== actual) throw refuse();
  const parts = folder ? folder.split(sep) : [];
  for (let i = 0; i < parts.length; i++) {
    if ((await lstat(input)).isSymbolicLink()) throw refuse();
    input = dirname(input);
  }
  if ((await lstat(input)).isSymbolicLink() || await realpath(input) !== root) throw refuse();
  const scope = parts.join('/');
  const objects = join(common, 'objects');
  const info = await optionalStat(join(objects, 'info'));
  if (!(await lstat(objects)).isDirectory() || (info && !info.isDirectory())
      || await optionalStat(join(objects, 'info', 'alternates'))) throw refuse();
  // A newly created empty tree can legitimately have no index yet.
  const index = await optionalStat(join(gitDir, 'index'));
  if (index ? !index.isFile() : (await git(root, ['ls-tree', '-z', commit])).length) throw refuse();
  const worktree = opaque(['checkout-worktree/1', await directoryIdentity(root), await directoryIdentity(gitDir)]);
  return { root, common, gitDir, scope, worktree };
}

async function branchStatus(root, commit) {
  let ref;
  try {
    ref = line(await git(root, ['symbolic-ref', '--quiet', 'HEAD']));
  } catch (error) {
    if (error?.code === 1) return { branch: null, upstream: null, tracking: null };
    throw error;
  }
  if (!ref.startsWith('refs/heads/') || /[\0\r\n]/u.test(ref)) throw refuse();
  const row = line(await git(root, [
    'for-each-ref', '--count=1', '--format=%(refname)%00%(objectname)%00%(upstream)%00%(upstream:track)',
    '--', ref,
  ])).split('\0');
  const [, head, tracking, track] = row;
  if (row.length !== 4 || row[0] !== ref || head !== commit) throw refuse();
  const branch = ref.slice('refs/heads/'.length);
  if (!tracking || track === '[gone]') return { branch, upstream: null, tracking };
  const counts = track === '' ? [] : track.slice(1, -1).split(', ');
  const upstream = { ahead: 0, behind: 0, freshness: 'local-tracking-ref' };
  if (track && (!track.startsWith('[') || !track.endsWith(']') || counts.length > 2)) throw refuse();
  for (const count of counts) {
    const match = /^(ahead|behind) ([1-9][0-9]*)$/u.exec(count);
    if (!match || upstream[match[1]] || !Number.isSafeInteger(Number(match[2]))) throw refuse();
    upstream[match[1]] = Number(match[2]);
  }
  return { branch, upstream, tracking };
}

async function localConfig(root) {
  // Filter in Git so credentials, URLs and unrelated settings never enter the host.
  const config = async (pattern, names = false) => {
    try {
      return records(await git(root, ['config', '--no-includes', '--null',
        ...(names ? ['--name-only'] : []), '--get-regexp', pattern]));
    } catch (error) {
      if (error.code === 1) return [];
      throw error;
    }
  };
  const [unsupported, entries] = await Promise.all([
    config('^(filter|include|includeif)[.]', true), config('^core[.](filemode|ignorecase|symlinks|autocrlf|eol)$'),
  ]);
  if (unsupported.length) throw refuse();
  const settings = new Map();
  for (const entry of entries) {
    const end = entry.indexOf('\n');
    const key = end < 0 ? entry : entry.slice(0, end);
    const value = end < 0 ? 'true' : entry.slice(end + 1);
    if (/^(?:filter\.|include\.|includeif\.)/iu.test(key)) throw refuse();
    if (['core.filemode', 'core.ignorecase', 'core.symlinks', 'core.autocrlf', 'core.eol'].includes(key)) {
      const normalized = value.toLowerCase();
      if (!/^(?:true|false|yes|no|on|off|1|0|input|lf|crlf|native)$/u.test(normalized)) throw refuse();
      settings.set(key.slice(5), normalized);
    }
  }
  return [...settings].map(([key, value]) => '\n\t' + key + ' = ' + value).join('');
}

async function optionalStat(path, options) {
  try {
    return await lstat(path, options);
  } catch (error) {
    if (error?.code !== 'ENOENT') throw error;
  }
}

async function copyGitRule(from, to) {
  const info = await optionalStat(from);
  if (!info) return;
  if (!info.isFile() || info.size > maxOutput) throw refuse();
  await copyFile(from, to);
}

async function scratchDirectory(dir, commit, settings, common) {
  await Promise.all(['objects', 'refs', 'info'].map(name => mkdir(join(dir, name))));
  const format = commit.length === 64 ? 1 : 0;
  await writeFile(join(dir, 'HEAD'), commit + '\n');
  await writeFile(join(dir, 'config'), '[core]\n\trepositoryformatversion = ' + format + settings + '\n'
    + (format ? '[extensions]\n\tobjectformat = sha256\n' : ''));
  const rules = join(common, 'info');
  const info = await optionalStat(rules);
  if (!info) return;
  if (!info.isDirectory()) throw refuse();
  for (const name of ['exclude', 'attributes']) {
    await copyGitRule(join(rules, name), join(dir, 'info', name));
  }
}

async function changedMetadata(root, scope, path) {
  const parts = path.split('/');
  if (parts.some(part => !part || part === '.' || part === '..' || /[\\\0]/u.test(part))
      || (scope && !path.startsWith(scope + '/'))) throw refuse();
  let current = root;
  let info;
  for (const [i, part] of parts.entries()) {
    current = join(current, part);
    info = await optionalStat(current, { bigint: true });
    if (!info) return null;
    if (i < parts.length - 1 && !info.isDirectory()) {
      if (info.isSymbolicLink()) throw refuse();
      return null;
    }
  }
  if (!info.isFile() && !info.isSymbolicLink()) throw refuse();
  return [info.dev, info.ino, info.mode, info.size, info.mtimeNs, info.ctimeNs].map(String);
}

async function observedChanges(project, scratch) {
  const env = {
    GIT_DIR: scratch, GIT_WORK_TREE: project.root,
    GIT_INDEX_FILE: join(project.gitDir, 'index'), GIT_OBJECT_DIRECTORY: join(project.common, 'objects'),
  };
  const pathspec = ['--', project.scope || '.'];
  const tracked = records(await git(project.root, ['ls-files', '-v', '--stage', '-z', ...pathspec], env));
  if (tracked.some(row => /^[Sa-z] |^[A-Z] 160000 /u.test(row))) throw refuse();
  const changes = records(await git(project.root, [
    'status', '--porcelain=v2', '-z', '--untracked-files=all', '--no-renames', '--ignore-submodules=all',
    ...pathspec,
  ], env));
  if (changes.length > maxChanges) throw refuse();
  const counts = { staged: 0, unstaged: 0, untracked: 0 };
  const observed = [];
  for (const row of changes) {
    let path;
    if (row.startsWith('? ')) {
      counts.untracked++;
      path = row.slice(2);
    } else {
      // Type 1 is an ordinary change, and u is an unmerged entry.
      const match = /^(?:1 ([A-Z.]{2}) (?:\S+ ){6}|u ([A-Z.]{2}) (?:\S+ ){8})([\s\S]+)$/u.exec(row);
      if (!match) throw refuse();
      const [staged, unstaged] = match[1] ?? match[2];
      counts.staged += staged === '.' ? 0 : 1;
      counts.unstaged += unstaged === '.' ? 0 : 1;
      path = match[3];
    }
    observed.push([row, await changedMetadata(project.root, project.scope, path)]);
  }
  return { counts, observed };
}

/** Observe one enrolled checkout at the expected commit using local evidence. */
export async function observeCheckout(directory, commit, inspect) {
  try {
    if (typeof directory !== 'string' || !directory || /[\0\r\n]/u.test(directory)
        || directory.split(process.platform === 'win32' ? /[/\\]/u : '/').includes('..')
        || typeof commit !== 'string' || !commitId.test(commit)) {
      throw refuse();
    }
    const project = await locate(directory, commit);
    const metadata = () => Promise.all([branchStatus(project.root, commit), localConfig(project.root)]);
    const [branch, settings] = await metadata();
    const scratch = await mkdtemp(join(tmpdir(), 'checkout-observation-'));
    try {
      await scratchDirectory(scratch, commit, settings, project.common);
      if (line(await git(project.root, ['cat-file', '-t', commit], {
        GIT_DIR: scratch, GIT_OBJECT_DIRECTORY: join(project.common, 'objects'),
      })) !== 'commit') throw refuse();
      const first = await observedChanges(project, scratch);
      // Bracket the entire linked read with observations in this one scratch
      // repository. No state or Git result survives into the next request.
      if (inspect) await inspect();
      const again = await observedChanges(project, scratch);
      const [end, [endBranch, endSettings]] = await Promise.all([locate(directory, commit), metadata()]);
      if (JSON.stringify(first) !== JSON.stringify(again)
          || JSON.stringify(project) !== JSON.stringify(end)
          || JSON.stringify(branch) !== JSON.stringify(endBranch)
          || settings !== endSettings) throw refuse();
      const status = {
        commit, branch: branch.branch, detached: branch.branch === null,
        ...first.counts, upstream: branch.upstream,
      };
      return {
        status, worktree: project.worktree,
        digest: opaque(['checkout-observation/1', project.worktree, project.scope, status, branch.tracking, first.observed]),
      };
    } finally {
      await rm(scratch, { recursive: true, force: true, maxRetries: 3 });
    }
  } catch {
    throw refuse();
  }
}
