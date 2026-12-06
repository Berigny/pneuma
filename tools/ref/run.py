"""A generator's three modes, shared by every tools/make_<name>_vectors.py.

    python3 tools/make_<name>_vectors.py           write the files
    python3 tools/make_<name>_vectors.py --check   fail if a fresh run differs
    python3 tools/make_<name>_vectors.py --cer DIR also run the checks against
                                                   a CER checkout at the
                                                   pinned commit

The generator's build() asserts its contract's numbers and rules and returns
{file name: envelope}, for the files of spikes/vectors/<name>/. Before
anything is written or compared, every file must pass the envelope checks
(tools/ref/envelope.py) and the writer's (tools/ref/canon.py), and every
case id in the tables of docs/contracts/<name>.md must name a vector case
(tools/ref/cases.py). A generator may also check the contract's text against
what it builds (contract_checks), such as a table that lists an enum. A run
with a problem writes nothing.

--check then fails when a committed file differs from the fresh one, is
missing, or when the folder holds a file the generator does not write. It
reads only its own folder, so other generators' folders never fail it.
"""

import sys

from . import ROOT, canon, cases, envelope

USAGE = "usage: {script} [--check] [--cer DIR]\n"


def plural(n, word):
    """"1 file", "2 files"."""
    return f"{n} {word}" if n == 1 else f"{n} {word}s"


def parse_args(argv):
    """(check, cer), or None for arguments the modes do not take."""
    check, cer = False, None
    rest = list(argv)
    while rest:
        arg = rest.pop(0)
        if arg == "--check":
            check = True
        elif arg == "--cer" and rest:
            cer = rest.pop(0)
        else:
            return None
    return check, cer


def problems(name, files, root=ROOT, errors=None, decimal_members=(), contract_checks=None):
    """Every problem with a fresh build, before anything is written: each
    file's name, envelope and text, then the contract's case ids that no
    case covers, then what contract_checks(contract text, files) finds."""
    out = []
    texts = {}
    names = []
    if not envelope.KEBAB.fullmatch(name):
        return [f"{name}: a contract's name is kebab-case"], texts
    if not files:
        out.append(f"{name}: the build gave no files")
    for rel, value in files.items():
        parts = rel.split("/")
        if not rel.endswith(".json") or "\\" in rel or any(not part or part.startswith(".") for part in parts):
            out.append(f"{rel}: a vector file is a .json path inside the generator's folder")
            continue
        found = envelope.problems(value, name, errors, decimal_members)
        out += [f"{rel}: {problem}" for problem in found]
        try:
            texts[rel] = canon.dumps(value)
        except canon.CanonError as err:
            # The envelope's value rules include the writer's, so this
            # adds a line only if the two ever part.
            if not found:
                out.append(f"{rel}: {err}")
        if isinstance(value, dict) and isinstance(value.get("cases"), list):
            names += [c["name"] for c in value["cases"] if isinstance(c, dict) and isinstance(c.get("name"), str)]
    contract = root / "docs" / "contracts" / f"{name}.md"
    if not contract.is_file():
        out.append(f"docs/contracts/{name}.md: no such contract")
    else:
        markdown = contract.read_text(encoding="utf-8")
        try:
            ids = cases.case_ids(markdown)
        except cases.CaseTableError as err:
            out += [f"docs/contracts/{name}.md: {p}" for p in err.problems]
        else:
            for case_id in cases.uncovered(ids, names):
                out.append(f"docs/contracts/{name}.md: case {case_id} has no vector case")
        if contract_checks is not None:
            out += [f"docs/contracts/{name}.md: {p}" for p in contract_checks(markdown, files)]
    return out, texts


def differences(folder, texts):
    """The files of the folder that differ from a fresh run, are missing, or
    are not written by it. Names starting with "." are left alone."""
    bad = []
    for rel, text in texts.items():
        path = folder / rel
        if not path.is_file() or path.read_bytes() != text.encode("utf-8"):
            bad.append(rel)
    if folder.is_dir():
        for path in sorted(folder.rglob("*")):
            rel = path.relative_to(folder).as_posix()
            if path.is_file() and rel not in texts and not any(part.startswith(".") for part in rel.split("/")):
                bad.append(rel)
    return bad


def main(argv, name, build, cer_checks=None, root=ROOT, errors=None, decimal_members=(), script=None,
         contract_checks=None):
    """Run a generator; returns the exit status.

    name: the contract, its folder under spikes/vectors/ and the middle of
    the generator's file name. build: () -> {file name: envelope}.
    cer_checks: (cer_dir) -> None, raising on a failed check.
    contract_checks: (contract text, {file name: envelope}) -> [problem], each
    a line naming what in the contract the build does not match.
    """
    args = parse_args(argv)
    if args is None:
        sys.stderr.write(USAGE.format(script=script or f"make_{name.replace('-', '_')}_vectors.py"))
        return 2
    check, cer = args
    files = build()
    if cer:
        if cer_checks is None:
            sys.stderr.write(f"{name}: no checks against CER for this contract\n")
        else:
            cer_checks(cer)
    found, texts = problems(name, files, root, errors, decimal_members, contract_checks)
    if found:
        done = "nothing compared" if check else "nothing written"
        sys.stderr.write(f"{name}: {plural(len(found), 'problem')}; {done}\n")
        for line in found:
            sys.stderr.write(f"  {line}\n")
        return 1
    folder = root / "spikes" / "vectors" / name
    if check:
        bad = differences(folder, texts)
        if bad:
            sys.stderr.write(f"{name}: vectors differ from a fresh run: " + ", ".join(bad) + "\n")
            return 1
        matches = "matches" if len(texts) == 1 else "match"
        sys.stderr.write(f"{name}: {plural(len(texts), 'vector file')} {matches} a fresh run\n")
        return 0
    for rel, text in texts.items():
        path = folder / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(text.encode("utf-8"))
    sys.stderr.write(f"{name}: wrote {plural(len(texts), 'file')} under {folder.relative_to(root).as_posix()}\n")
    extra = [rel for rel in differences(folder, texts) if rel not in texts]
    if extra:
        sys.stderr.write(f"{name}: files this generator does not write: " + ", ".join(extra) + "\n")
        return 1
    return 0
