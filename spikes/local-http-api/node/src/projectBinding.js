import { execFile } from 'node:child_process';
import { lstat, readFile, realpath, stat } from 'node:fs/promises';
import { dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';
import { promisify } from 'node:util';

const run = promisify(execFile);
const format = 'project-binding/1';
const commitId = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/;
const hostEnvironment = new Set(['PATH', 'SYSTEMROOT', 'WINDIR', 'TEMP', 'TMP', 'TMPDIR']);

function refusal() {
  return new Error('Project binding could not be verified');
}

async function git(location, args) {
  const env = Object.fromEntries(
    Object.entries(process.env).filter(([name]) => hostEnvironment.has(name.toUpperCase())),
  );
  Object.assign(env, {
    GIT_CONFIG_NOSYSTEM: '1',
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_GRAFT_FILE: '/dev/null',
    GIT_NO_LAZY_FETCH: '1',
    GIT_ALLOW_PROTOCOL: '',
    GIT_TERMINAL_PROMPT: '0',
  });
  const { stdout } = await run(process.platform === 'win32' ? 'git.exe' : 'git', [
    '--no-optional-locks', '--no-replace-objects', '-c', 'core.commitGraph=false', ...location, ...args,
  ], {
    // Keep executable lookup in a host directory. Git discovers the checkout through -C.
    cwd: dirname(process.execPath), env, timeout: 5000, maxBuffer: 65536, windowsHide: true,
  });
  return stdout.replace(/\r?\n$/, '');
}

async function directoryId(path) {
  const info = await stat(path, { bigint: true });
  if (!info.isDirectory() || info.ino <= 0n) throw refusal();
  return { device: String(info.dev), inode: String(info.ino) };
}

async function scopedFolder(input, canonical, root) {
  const scope = relative(root, canonical);
  if (isAbsolute(scope) || resolve(root, scope) !== canonical) throw refusal();
  const parts = scope ? scope.split(sep) : [];
  if (parts.includes('..')) throw refusal();

  // Verify the path as given inside the checkout, including the checkout root.
  // A platform alias above that root can still resolve to the same checkout.
  let path = input;
  for (let i = 0; i < parts.length; i++) {
    if ((await lstat(path)).isSymbolicLink()) throw refusal();
    path = dirname(path);
  }
  if ((await lstat(path)).isSymbolicLink() || await realpath(path) !== root) throw refusal();
  return parts.join('/');
}

async function checkWorktree(root, gitDir, commonDir) {
  const marker = join(root, '.git');
  const info = await lstat(marker);
  if (gitDir === commonDir) {
    if (!info.isDirectory() || await realpath(marker) !== commonDir) throw refusal();
    return;
  }

  if (!info.isFile() || dirname(gitDir) !== join(commonDir, 'worktrees')) throw refusal();
  const backlinkPath = join(gitDir, 'gitdir');
  const registration = await lstat(backlinkPath);
  if (!registration.isFile() || registration.size > 65536) throw refusal();
  const backlink = (await readFile(backlinkPath, 'utf8')).replace(/\r?\n$/, '');
  if (!backlink || /[\r\n\0]/.test(backlink)
      || await realpath(resolve(gitDir, backlink)) !== marker) throw refusal();
}

async function inspect(directory) {
  if (typeof directory !== 'string' || !directory || /[\r\n\0]/.test(directory)
      || directory.split(process.platform === 'win32' ? /[/\\]/ : '/').includes('..')) {
    throw refusal();
  }
  const input = resolve(directory);
  const actual = await realpath(input);
  const result = await git(['-C', actual], [
    'rev-parse', '--path-format=absolute', '--show-toplevel', '--git-common-dir', '--absolute-git-dir',
    '--is-inside-work-tree', '--verify', 'HEAD^{commit}',
  ]);
  const paths = result.split(/\r?\n/);
  const [reportedRoot, reportedCommon, reportedGit, inside, commit] = paths;
  if (paths.length !== 5 || inside !== 'true' || !commitId.test(commit)
      || !paths.slice(0, 3).every(path => isAbsolute(path) && !/[\r\n\0]/.test(path))) {
    throw refusal();
  }

  const [root, commonDir, gitDir] = await Promise.all(
    [reportedRoot, reportedCommon, reportedGit].map(path => realpath(path)),
  );
  const scope = await scopedFolder(input, actual, root);
  await checkWorktree(root, gitDir, commonDir);
  return { commonDir, scope, ...await directoryId(commonDir), commit };
}

async function sameDirectory(expected) {
  const current = await directoryId(expected.commonDir);
  return current.device === expected.device && current.inode === expected.inode;
}

// Only the current resolution owns these results. A new read or a guard
// starts from a fresh inspection, including after a branch switch.
function ancestryReader(project) {
  let recent;
  return async prior => {
    if (typeof prior !== 'string' || prior.length !== project.commit.length || !commitId.test(prior)) return false;
    try {
      if (!await sameDirectory(project)) return false;
      // A bounded walk emits commit IDs, never tags or replacement refs.
      // Fall back to the full check for older or unrelated commits.
      recent ??= git(['--git-dir', project.commonDir],
        ['rev-list', '--max-count=512', project.commit]).then(text => new Set(text.split(/\r?\n/)));
      if ((await recent).has(prior)) return await sameDirectory(project);
    } catch { /* An incomplete walk proves nothing. */ }
    return isAncestorAt(project, prior);
  };
}

async function isAncestorAt(project, prior) {
  if (typeof prior !== 'string' || prior.length !== project.commit.length || !commitId.test(prior)) return false;
  try {
    if (!await sameDirectory(project)) return false;
    const location = ['--git-dir', project.commonDir];
    const type = await git(location, ['cat-file', '-t', prior]);
    if (type !== 'commit') return false;
    await git(location, ['merge-base', '--is-ancestor', prior, project.commit]);
    return await sameDirectory(project);
  } catch {
    return false;
  }
}

/** Enrol a local project folder at its current checked-out commit. */
export async function bindProject(directory) {
  try {
    const { commit, ...project } = await inspect(directory);
    return { binding: { format, ...project, enrollmentCommit: commit }, commit };
  } catch {
    throw refusal();
  }
}

/** Resolve the enrolled scope and check ancestry against the returned commit. */
export async function resolveProject(directory, binding) {
  try {
    const project = await inspect(directory);
    const isAncestor = ancestryReader(project);
    if (binding?.format !== format || binding.commonDir !== project.commonDir
        || binding.scope !== project.scope || binding.device !== project.device
        || binding.inode !== project.inode || (binding.enrollmentCommit !== project.commit && !await isAncestor(binding.enrollmentCommit))) {
      throw refusal();
    }
    return { commit: project.commit, isAncestor };
  } catch {
    throw refusal();
  }
}
