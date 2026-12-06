"""tools/vectors.toml, and the vectors job that runs every generator it names.

The manifest maps each folder under spikes/vectors/ to the generator that
writes it; "." stands for the files directly in spikes/vectors/. It lives
outside spikes/vectors/, so no generator reads it as a vector file.

    python3 tools/check_vectors.py               every generator with --check
    python3 tools/check_vectors.py --claims-only only that the manifest is
                                                 sound and claims every folder
    python3 tools/check_vectors.py --cer DIR     every generator with --check
                                                 and --cer DIR

The job fails on a folder no generator claims, a claimed folder that is
missing, a manifest entry it cannot read, and any generator whose --check
fails. It reports every one of these, not only the first.
"""

import os
import re
import subprocess
import sys
import tomllib

from . import ROOT, envelope, run

MANIFEST = "tools/vectors.toml"
VECTORS = "spikes/vectors"
GENERATOR = re.compile(r"tools/make_[a-z0-9]+(_[a-z0-9]+)*_vectors\.py")
USAGE = "usage: check_vectors.py [--claims-only] [--cer DIR]\n"


class ManifestError(ValueError):
    """Every problem with the manifest, one per line."""

    def __init__(self, problems):
        super().__init__("\n".join(problems))
        self.problems = problems


def load(root=ROOT):
    """{folder: generator path} from the manifest. Raises ManifestError."""
    path = root / MANIFEST
    try:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise ManifestError([f"{MANIFEST}: missing"]) from None
    except (tomllib.TOMLDecodeError, UnicodeDecodeError) as err:
        raise ManifestError([f"{MANIFEST}: not TOML ({err})"]) from None
    problems = [f"{MANIFEST}: unknown table or key {key!r}" for key in data if key != "folders"]
    folders = data.get("folders")
    if not isinstance(folders, dict):
        raise ManifestError(problems + [f"{MANIFEST}: no [folders] table"])
    out = {}
    for folder, script in folders.items():
        if folder != "." and not envelope.KEBAB.fullmatch(folder):
            problems.append(f"{MANIFEST}: folder {folder!r} is neither \".\" nor a kebab-case name")
        elif not isinstance(script, str) or not GENERATOR.fullmatch(script):
            problems.append(f"{MANIFEST}: folder {folder!r} names no tools/make_<name>_vectors.py")
        elif not (root / script).is_file():
            problems.append(f"{MANIFEST}: folder {folder!r} names {script}, which does not exist")
        else:
            out[folder] = script
    if problems:
        raise ManifestError(problems)
    return out


def unclaimed(root, folders):
    """Folders and files under spikes/vectors/ that no entry claims, and
    claimed folders that are missing. Names starting with "." are left
    alone."""
    vectors = root / VECTORS
    if not vectors.is_dir():
        return [f"{VECTORS}/: missing"]
    problems = []
    for entry in sorted(vectors.iterdir()):
        if entry.name.startswith("."):
            continue
        if entry.is_dir() and entry.name not in folders:
            problems.append(f"{VECTORS}/{entry.name}/: no generator in {MANIFEST} claims this folder")
        elif not entry.is_dir() and "." not in folders:
            problems.append(f"{VECTORS}/{entry.name}: no generator in {MANIFEST} claims the files directly in {VECTORS}/")
    for folder in folders:
        if folder != "." and not (vectors / folder).is_dir():
            problems.append(f"{VECTORS}/{folder}/: claimed in {MANIFEST} but missing")
    return problems


def generators(folders):
    """Each generator once, in the manifest's order."""
    return list(dict.fromkeys(folders.values()))


def parse_args(argv):
    """(claims_only, cer), or None for arguments the job does not take."""
    claims_only, cer = False, None
    rest = list(argv)
    while rest:
        arg = rest.pop(0)
        if arg == "--claims-only":
            claims_only = True
        elif arg == "--cer" and rest:
            cer = rest.pop(0)
        else:
            return None
    return claims_only, cer


def main(argv, root=ROOT):
    """The vectors job; returns the exit status."""
    args = parse_args(argv)
    if args is None:
        sys.stderr.write(USAGE)
        return 2
    claims_only, cer = args
    try:
        folders = load(root)
    except ManifestError as err:
        problems, folders = list(err.problems), {}
    else:
        problems = []
    if folders:
        problems += unclaimed(root, folders)
    scripts = [] if claims_only or not folders else generators(folders)
    for script in scripts:
        command = [sys.executable, "-B", str(root / script), "--check"]
        if cer:
            # Generators run from the root, so a relative path is made whole.
            command += ["--cer", os.path.abspath(cer)]
        sys.stderr.flush()
        if subprocess.run(command, cwd=root, check=False).returncode != 0:
            problems.append(f"{script} --check failed")
    if problems:
        sys.stderr.write(f"vectors: {run.plural(len(problems), 'problem')}\n")
        for line in problems:
            sys.stderr.write(f"  {line}\n")
        return 1
    if claims_only:
        sys.stderr.write(f"vectors: {MANIFEST} claims every folder under {VECTORS}/\n")
    else:
        passes = "passes" if len(scripts) == 1 else "pass"
        sys.stderr.write(f"vectors: {MANIFEST} claims every folder, and its {run.plural(len(scripts), 'generator')} {passes} --check\n")
    return 0
