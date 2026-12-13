"""Synthetic Epic 40 shared-vocabulary spike.

This spike uses the reference rule engine (tools/ref/reason.py) and the rule
set in spikes/epic40-query.toml to trace the reporting requirement change
through the obligation, software and design-system kinds. It is entirely
synthetic: every identifier, revision, API release, pattern version and test is
invented for the fixture.

Test results enter as CI-captured test-run reports admitted under
docs/contracts/ontology.md section 4 (the decision of 2026-12-12: captured runs
only). A pasted report is refused and supports nothing. Each snapshot's inputs
are pinned by hash, so replay detects an altered input and reports an erased
report as unavailable (RULE-40-06).

Each kind's profile is versioned data (E40-T07): a TOML file under the epic's
fixtures/profiles/, its bytes pinned by sha256 in profiles.toml there. A run
reads the profiles, refuses one whose bytes differ from its pin, checks each
against the rule set, and reads each kind's result through its profile. Every
snapshot names the id and sha256 of each profile it used and of the rule set,
and replays under those versions. A changed profile is a new version beside
the old one, so an old snapshot still replays to its old result.

Each snapshot's inventory declares the inventory facts it covers and the read
seq it was read at (E40-T08). A declared fact the read did not find gives a
scoped missing entry: the focus, the path, the kind whose result rests on it,
the declared inventory and the read seq, as the ontology contract section 4.2
spells a missing entry. It is never a fact: no run reads it, so it never
refutes and never overturns, and the kind's status stays unknown. Snapshot D
declares the design-system pattern and the read found none. A later snapshot,
D-later, revisits D with the pattern's checked state: it has no missing entry
and gives the design-system result, and D keeps its entry as of its own seq.

Run with Python 3.11 or later:
    python3 -B tools/spike_epic40_query.py
"""

import copy
import json
import re
import tomllib
from pathlib import Path

from ref import canon, ontology, reason


ROOT = Path(__file__).resolve().parents[1]
RULE_SET_PATH = ROOT / "spikes" / "epic40-query.toml"
PROFILE_DIR = ROOT / "development" / "epics" / "epic-40-shared-vocabularies" / "fixtures" / "profiles"
INDEX_NAME = "profiles.toml"
INDEX_FORMAT = "pneuma-epic40-profiles/0"
PROFILE_FORMAT = "pneuma-epic40-profile/0"
KINDS = ("obligation", "software", "design-system")
NODES = tuple(str(n) for n in range(8))
# The arguments a profile's status atom may take, read from the snapshot.
STATUS_ARGS = ("snapshot", "api")
VERSION = re.compile(r"[0-9]+\.[0-9]+\.[0-9]+")
FILE_NAME = re.compile(r"[a-z0-9][a-z0-9.-]*\.toml")
# The inventory facts a snapshot's inventory may declare, keyed by the
# snapshot, in the fixture's read order (reporting-case.md, "Inventory and
# read sequence", items 1 to 3), and the kind whose result rests on each.
DECLARABLE = {"snapshot_requirement": "obligation", "snapshot_api": "software",
              "snapshot_pattern": "design-system"}

REQUIREMENT = "req:REOR-EVIDENCE-001"
BASELINE_REV = "rev:REOR-EVIDENCE-001/1.0"
REVISED_REV = "rev:REOR-EVIDENCE-001/2.0"
API_BASELINE = "api:reor-api/1.2.0"
API_REVISED = "api:reor-api/1.3.0"
RECEIPT = "entity:RECEIPT-2026-Q1"
APPROVED_REF = "entity:APPROVED-REF-42"
WRONG_ENTITY = "entity:UNRELATED-RECEIPT"
PATTERN_BASELINE = "ui:upload-field/4.1.0"
PATTERN_CORRECTED = "ui:upload-field/4.2.0"


def atom(pred, *args):
    return (pred, *args)


def snapshot_facts(name, *, revision, api, implements, draft_ok,
                   receipt=None, exception=None, refused=False,
                   wrong_entity=False, pattern_version=None,
                   pattern_guidance=None):
    """Build one synthetic snapshot: its inventory facts, and the test atoms
    its CI-captured test-run report states as passed."""
    tests = []
    facts = [
        atom("snapshot_requirement", name, revision),
        atom("snapshot_api", name, api),
        atom("api_implements", api, implements),
    ]
    if revision == BASELINE_REV:
        facts.append(atom("revision_baseline", revision))
    else:
        facts.append(atom("revision_revised", revision))

    if draft_ok:
        tests.append(atom("test_draft_ok", api))

    if receipt is not None:
        tests.append(atom("test_submit_receipt", api, receipt))
        if receipt == RECEIPT:
            facts.append(atom("is_receipt", receipt))
        if wrong_entity:
            facts.append(atom("same_name_wrong_entity", receipt))

    if exception is not None:
        tests.append(atom("test_submit_exception", api, exception))
        if exception == APPROVED_REF:
            facts.append(atom("is_approved_reference", exception))

    if refused:
        tests.append(atom("test_submit_refused", api))

    if pattern_version is not None:
        facts.append(atom("snapshot_pattern", name, pattern_version))
        if pattern_guidance == "optional":
            facts.append(atom("pattern_guidance_optional", pattern_version))
        elif pattern_guidance == "required":
            facts.append(atom("pattern_guidance_required", pattern_version))

    return tuple(facts), tuple(tests)


def test_report(api, tests, path="ci-capture"):
    """The test-run report for an API release, captured from CI unless a
    path says otherwise. Its one input is the pinned release artifact."""
    output = {"passed": [list(t) for t in tests]}
    return {"tool": "example-test-runner", "tool_version": "1.0.0", "kind": "test-run", "path": path,
            "inputs": [artifact_hash(api)], "output_sha256": ontology.output_hash(output), "output": output}


def artifact_hash(api):
    return ontology.sha256(f"synthetic release artifact {api}\n")


SNAPSHOTS = {
    "A": snapshot_facts(
        "A",
        revision=BASELINE_REV,
        api=API_BASELINE,
        implements=BASELINE_REV,
        draft_ok=True,
        pattern_version=PATTERN_BASELINE,
        pattern_guidance="optional",
    ),
    "B": snapshot_facts(
        "B",
        revision=REVISED_REV,
        api=API_REVISED,
        implements=REVISED_REV,
        draft_ok=True,
        receipt=RECEIPT,
        exception=APPROVED_REF,
        refused=True,
        pattern_version=PATTERN_BASELINE,
        pattern_guidance="optional",
    ),
    "C": snapshot_facts(
        "C",
        revision=REVISED_REV,
        api=API_REVISED,
        implements=REVISED_REV,
        draft_ok=True,
        receipt=RECEIPT,
        exception=APPROVED_REF,
        refused=True,
        pattern_version=PATTERN_CORRECTED,
        pattern_guidance="required",
    ),
    "D": snapshot_facts(
        "D",
        revision=REVISED_REV,
        api=API_REVISED,
        implements=REVISED_REV,
        draft_ok=True,
        receipt=RECEIPT,
        exception=APPROVED_REF,
        refused=True,
        # pattern evidence omitted
    ),
    "wrong-version": snapshot_facts(
        "wrong-version",
        revision=REVISED_REV,
        api=API_BASELINE,
        implements=BASELINE_REV,
        draft_ok=True,
        receipt=RECEIPT,
        exception=APPROVED_REF,
        refused=True,
    ),
    "wrong-entity": snapshot_facts(
        "wrong-entity",
        revision=REVISED_REV,
        api=API_REVISED,
        implements=REVISED_REV,
        draft_ok=True,
        receipt=WRONG_ENTITY,
        exception=APPROVED_REF,
        refused=True,
        wrong_entity=True,
    ),
    "missing-receipt": snapshot_facts(
        "missing-receipt",
        revision=REVISED_REV,
        api=API_REVISED,
        implements=REVISED_REV,
        draft_ok=True,
        receipt=None,
        exception=APPROVED_REF,
        refused=True,
    ),
    "pasted-tests": snapshot_facts(
        "pasted-tests",
        revision=REVISED_REV,
        api=API_REVISED,
        implements=REVISED_REV,
        draft_ok=True,
        receipt=RECEIPT,
        exception=APPROVED_REF,
        refused=True,
    ),
    # A later read of D (E40-T08): the same case, now with the checked state
    # of the pattern the fixture names for D.
    "D-later": snapshot_facts(
        "D-later",
        revision=REVISED_REV,
        api=API_REVISED,
        implements=REVISED_REV,
        draft_ok=True,
        receipt=RECEIPT,
        exception=APPROVED_REF,
        refused=True,
        pattern_version=PATTERN_BASELINE,
        pattern_guidance="optional",
    ),
}

API = {
    "A": API_BASELINE,
    "B": API_REVISED,
    "C": API_REVISED,
    "D": API_REVISED,
    "wrong-version": API_BASELINE,
    "wrong-entity": API_REVISED,
    "missing-receipt": API_REVISED,
    "pasted-tests": API_REVISED,
    "D-later": API_REVISED,
}

# How each snapshot's test report reached the log.
PATHS = {name: "paste" if name == "pasted-tests" else "ci-capture" for name in SNAPSHOTS}

# What each snapshot's inventory declares. The four controls test the
# software kind and declare no pattern: the design-system kind is outside
# their scope, so they give it no missing entry.
CONTROLS = ("wrong-version", "wrong-entity", "missing-receipt", "pasted-tests")
DECLARED = {name: tuple(p for p in DECLARABLE if name not in CONTROLS or p != "snapshot_pattern")
            for name in SNAPSHOTS}
# The read seq of each snapshot's inventory: a decimal string, in the order
# the snapshots were read, so D-later is read after D.
READ_SEQ = {name: str(seq) for seq, name in enumerate(SNAPSHOTS, 1)}
# A later snapshot names the one it revisits.
PRIOR = {"D-later": "D"}

EXPECTED = {
    "A": {
        "obligation": "satisfied",
        "software": None,
        "design-system": None,
        "reason": "baseline revision permits submission without evidence",
    },
    "B": {
        "obligation": "satisfied",
        "software": "satisfied",
        "design-system": "review-needed",
        "reason": "revised API passes all cases, but the old pattern guidance is stale",
    },
    "C": {
        "obligation": "satisfied",
        "software": "satisfied",
        "design-system": "satisfied",
        "reason": "revised API passes all cases and the corrected pattern guidance matches",
    },
    "D": {
        "obligation": "satisfied",
        "software": "satisfied",
        "design-system": None,
        "reason": "revised API passes all cases; pattern evidence omitted so design-system status is unknown",
    },
    "wrong-version": {
        "obligation": None,
        "software": None,
        "design-system": None,
        "reason": "baseline API release is not linked to the revised requirement revision",
    },
    "wrong-entity": {
        "obligation": None,
        "software": None,
        "design-system": None,
        "reason": "the receipt test names an entity that is not a verified receipt",
    },
    "missing-receipt": {
        "obligation": None,
        "software": None,
        "design-system": None,
        "reason": "the default receipt submission case has no checked evidence",
    },
    "pasted-tests": {
        "obligation": None,
        "software": None,
        "design-system": None,
        "reason": "the test report was pasted, so it is inferred and supports nothing",
    },
    "D-later": {
        "obligation": "satisfied",
        "software": "satisfied",
        "design-system": "review-needed",
        "reason": "a later read of D carries the pattern's checked state: the old pattern guidance is stale",
    },
}

# The path of each snapshot's missing entries; a snapshot not named has none.
EXPECTED_MISSING = {"D": ["snapshot_pattern"]}


class Refused(Exception):
    """A profile, an index or a rule set the run will not read."""

    def __init__(self, code, detail):
        super().__init__(f"{code}: {detail}")
        self.code = code
        self.detail = detail


# --- The rule set and the profiles, as data --------------------------------


def load_rules(path=RULE_SET_PATH):
    """The rule set: its id, the sha256 of its bytes, its text and its
    compiled form."""
    data = path.read_bytes()
    text = data.decode("utf-8")
    rule_set = reason.parse_toml(text)
    return {"id": rule_set.id, "sha256": canon.sha256_hex(data), "text": text,
            "set": rule_set, "compiled": reason.compile_set(rule_set)}


def _text(value):
    return isinstance(value, str) and value.strip() != ""


def check_profile(profile, rules):
    """Every problem of a parsed profile against the rule set, as text. A
    profile with none is one the run can read."""
    problems = []
    rule_set = rules["set"]
    rule_ids = {r.id for r in rule_set.rules} | {o.id for o in rule_set.overturns}
    derived = {p.name: len(p.args) for p in rule_set.predicates if p.origin == "derived"}
    predicates = {p.name for p in rule_set.predicates}

    if profile.get("format") != PROFILE_FORMAT:
        problems.append(f"format is not {PROFILE_FORMAT}")
    kind, version = profile.get("kind"), profile.get("version")
    if kind not in KINDS:
        problems.append(f"kind {kind!r} is not one of {', '.join(KINDS)}")
    if not isinstance(version, str) or not VERSION.fullmatch(version):
        problems.append(f"version {version!r} is not MAJOR.MINOR.PATCH")
    if profile.get("id") != f"pneuma-epic40-{kind}/{version}":
        problems.append(f"id {profile.get('id')!r} does not name its kind and version")
    if not _text(profile.get("kind_address")):
        problems.append("no kind_address")
    scope = profile.get("scope")
    if not isinstance(scope, dict) or not _text(scope.get("in")) or not _text(scope.get("out")):
        problems.append("scope needs in and out")

    # Eight nodes, 0 to 7 in order, each with its question and both passes.
    nodes = profile.get("node")
    if not isinstance(nodes, list) or tuple(n.get("node") for n in nodes) != NODES:
        problems.append("nodes are not 0 to 7 in order")
    else:
        for n in nodes:
            for key in ("name", "question", "constraint", "adaptation"):
                if not _text(n.get(key)):
                    problems.append(f"node {n['node']} has no {key}")

    # The O pass's requirements, the X pass's defaults and exceptions.
    for key in ("requirement", "default", "exception"):
        entries = profile.get(key)
        if not isinstance(entries, list) or not entries:
            problems.append(f"no {key}")
            continue
        for e in entries:
            if not _text(e.get("says")):
                problems.append(f"a {key} says nothing")
            names = e.get("rules")
            if not isinstance(names, list):
                problems.append(f"a {key} has no list of rules")
                continue
            for r in names:
                if r not in rule_ids:
                    problems.append(f"{key} names {r!r}, which is not in {rule_set.id}")
    evidence = profile.get("evidence")
    if not isinstance(evidence, list) or not all(_text(e) for e in evidence):
        problems.append("evidence is not a list of text")

    # How a run reads the kind's result.
    statuses = profile.get("status")
    if not isinstance(statuses, list) or not statuses:
        problems.append("no status")
    else:
        names = [s.get("name") for s in statuses]
        if len(set(names)) != len(names) or not all(_text(n) for n in names):
            problems.append("status names are not distinct")
        for s in statuses:
            atom, args = s.get("atom"), s.get("args")
            if atom not in derived:
                problems.append(f"status {s.get('name')!r} reads {atom!r}, which {rule_set.id} does not derive")
            elif not isinstance(args, list) or len(args) != derived[atom] or any(a not in STATUS_ARGS for a in args):
                problems.append(f"status {s.get('name')!r} gives {atom} the wrong arguments")
    if "why_not" in profile and profile["why_not"] not in {r.id for r in rule_set.rules}:
        problems.append(f"why_not names {profile['why_not']!r}, which is not a rule of {rule_set.id}")

    # External terms: each affects no conclusion, or is pinned as a module.
    for t in profile.get("term", []):
        for key in ("local", "external", "label", "source", "source_version", "licence", "direction", "adopted"):
            if not _text(t.get(key)):
                problems.append(f"a term has no {key}")
        if t.get("affects") == "none":
            # Affecting nothing is checked, not taken on trust: no rule may
            # read the term, by its id or by a predicate named for it.
            label = str(t.get("label", "")).replace(" ", "_")
            if str(t.get("external")) in rules["text"] or label in predicates:
                problems.append(f"term {t.get('external')} is marked as affecting nothing, but {rule_set.id} reads it")
        elif t.get("affects") == "conclusion":
            module = t.get("module")
            if not isinstance(module, dict) or not _text(module.get("module")) or not _text(module.get("sha256")):
                problems.append(f"term {t.get('external')} affects a conclusion and is not pinned to a module")
        else:
            problems.append(f"term {t.get('external')} says neither affects = none nor conclusion")
    return problems


def read_profile(data, rules):
    """One profile from its bytes: its id, kind, sha256, text and data.
    Raises Refused when the profile cannot be read or fails its checks."""
    try:
        text = data.decode("utf-8")
        profile = tomllib.loads(text)
    except (UnicodeDecodeError, tomllib.TOMLDecodeError) as e:
        raise Refused("bad-profile", f"not TOML: {e}") from None
    problems = check_profile(profile, rules)
    if problems:
        raise Refused("bad-profile", f"{profile.get('id')}: {problems[0]}")
    return {"id": profile["id"], "kind": profile["kind"], "sha256": canon.sha256_hex(data),
            "text": text, "profile": profile}


def load_profiles(rules, directory=PROFILE_DIR):
    """Every profile version the index pins, and the version each kind's new
    snapshots use. Returns (library, current): {id: profile} and {kind: id}.

    A file whose bytes differ from the sha256 the index pins is refused: a
    changed profile is a new version, in a new file with a new entry."""
    index = tomllib.loads((directory / INDEX_NAME).read_text(encoding="utf-8"))
    if index.get("format") != INDEX_FORMAT:
        raise Refused("bad-index", f"format is not {INDEX_FORMAT}")
    library = {}
    for entry in index.get("profile", []):
        name = entry.get("path", "")
        if not FILE_NAME.fullmatch(name) or name == INDEX_NAME:
            raise Refused("bad-index", f"path {name!r} is not a profile file in {directory.name}/")
        data = (directory / name).read_bytes()
        if canon.sha256_hex(data) != entry.get("sha256"):
            raise Refused("profile-changed",
                          f"{name}: its bytes differ from the sha256 the index pins; a changed profile is a new version")
        profile = read_profile(data, rules)
        if profile["id"] != entry.get("id") or profile["id"] in library:
            raise Refused("bad-index", f"{name}: id {profile['id']!r} is not the index's {entry.get('id')!r}, or repeats")
        library[profile["id"]] = profile
    current = index.get("current", {})
    if set(current) != set(KINDS):
        raise Refused("bad-index", "current does not name one version for each kind")
    for kind, pid in current.items():
        if pid not in library or library[pid]["kind"] != kind:
            raise Refused("bad-index", f"current {kind} is {pid!r}, which is not a {kind} profile in the index")
    return library, dict(current)


def new_version(profile, version, edits, rules):
    """A new version of a profile: its text with the version moved and each
    (old, new) edit made once. The result is read and checked as a file is."""
    old = profile["profile"]["version"]
    text = profile["text"]
    for before, after in ((f'id = "{profile["id"]}"', f'id = "{profile["id"].rsplit("/", 1)[0]}/{version}"'),
                          (f'version = "{old}"', f'version = "{version}"'), *edits):
        if text.count(before) != 1:
            raise Refused("bad-edit", f"{before!r} does not occur once in {profile['id']}")
        text = text.replace(before, after)
    return read_profile(text.encode("utf-8"), rules)


# --- Snapshots ---------------------------------------------------------------


def named(profiles):
    """The id and sha256 of each profile, in kind order: what a snapshot
    records and a result says it used."""
    return [{"kind": k, "id": profiles[k]["id"], "sha256": profiles[k]["sha256"]} for k in KINDS]


def declared(name, profiles, rules):
    """What a snapshot's inventory declares: its id, the inventory facts it
    covers, in read order, and the read seq it was read at. A later snapshot
    also names the one it revisits, by name, read seq and the digest of its
    bundle."""
    out = {"inventory": f"inventory:epic40/{name}", "declares": list(DECLARED[name]),
           "read_seq": READ_SEQ[name]}
    if name in PRIOR:
        prior = PRIOR[name]
        out["prior"] = {"snapshot": prior, "read_seq": READ_SEQ[prior],
                        "sha256": canon.digest(plain(bundle(prior, profiles, rules)))}
    return out


def bundle(name, profiles, rules):
    """A snapshot's pinned inputs: its inventory facts with their hash, what
    its inventory declares with its hash, its test report, and the id and
    sha256 of each profile and of the rule set it is read under."""
    inventory, tests = SNAPSHOTS[name]
    inv = sorted(list(f) for f in inventory)
    decl = declared(name, profiles, rules)
    return {"snapshot": name, "inventory": inv, "inventory_sha256": canon.digest(inv),
            "declared": decl, "declared_sha256": canon.digest(decl),
            "pinned": [artifact_hash(API[name])], "report": test_report(API[name], tests, PATHS[name]),
            "rule_set": {"id": rules["id"], "sha256": rules["sha256"]},
            "profiles": named(profiles)}


def facts_of(saved):
    """The facts a saved bundle gives: its inventory and whatever its report
    admits. Returns (facts, admission), where admission is "admitted", a
    refusal code, "altered-input" or "unavailable"."""
    if canon.digest(saved["inventory"]) != saved["inventory_sha256"]:
        return None, "altered-input"
    if canon.digest(saved["declared"]) != saved["declared_sha256"]:
        return None, "altered-input"
    rep = saved["report"]
    if rep.get("erased"):
        return None, "unavailable"
    if ontology.output_hash(rep["output"]) != rep["output_sha256"]:
        return None, "altered-input"
    inventory = tuple(tuple(f) for f in saved["inventory"])
    try:
        admitted = ontology.admit(rep, {"pinned": saved["pinned"]})
    except ontology.Refused as e:
        return inventory, e.code
    return inventory + tuple(tuple(f) for f in admitted["facts"]), "admitted"


def status(run, saved, profiles):
    """Each kind's result, read through its profile: the first status whose
    atom holds, else None, with the profile's why_not rule explained."""
    api = next((f[2] for f in saved["inventory"] if f[0] == "snapshot_api"), None)
    args = {"snapshot": saved["snapshot"], "api": api}
    out = {"why_not": {}}
    for kind in KINDS:
        profile = profiles[kind]["profile"]
        out[kind] = None
        for s in profile["status"]:
            if all(args[a] is not None for a in s["args"]) \
                    and reason.why(run, (s["atom"], *(args[a] for a in s["args"]))):
                out[kind] = s["name"]
                break
        first = profile["status"][0]
        if out[kind] is None and "why_not" in profile and all(args[a] is not None for a in first["args"]):
            head = (first["atom"], *(args[a] for a in first["args"]))
            out["why_not"][kind] = reason.why_not(run, profile["why_not"], head)
    return out


def missing(saved):
    """The scoped missing entries of a saved snapshot: one for each inventory
    fact its inventory declares that the read did not find for the
    snapshot. Each names the focus, the path, the kind whose result rests on
    it, the declared inventory, by id and by the hash of its facts, and the
    read seq. It says what was looked at, not that the fact is false: no run
    reads it, so it never refutes and never overturns (ontology contract
    section 4.2), and it is read from the bundle, never from the run."""
    decl, name = saved["declared"], saved["snapshot"]
    found = {f[0] for f in saved["inventory"] if f[0] in DECLARABLE and f[1] == name}
    return [{"focus": name, "path": p, "kind": DECLARABLE[p], "inventory": decl["inventory"],
             "inventory_sha256": saved["inventory_sha256"], "read_seq": decl["read_seq"]}
            for p in decl["declares"] if p not in found]


def read(saved, facts, admission, profiles, rules):
    """A result: the profiles it used, the admission, each kind's status,
    the snapshot's scoped missing entries and the derivation. The run reads
    the facts alone; the missing entries are read beside it."""
    run = reason.run(rules["compiled"], facts)
    return {"profiles": named(profiles), "admission": admission,
            "status": status(run, saved, profiles), "missing": missing(saved),
            "derivation": run.to_json()}


def replay(saved, library, rules, use=None):
    """Replay a saved snapshot offline. Each profile is the version the
    snapshot recorded, unless use ({kind: id}) names another; the result says
    which it used. Returns (result, code): "replayed", or the reason nothing
    ran: "altered-rules", "no-profile", "unavailable-profile",
    "altered-profile", "altered-input" or "unavailable"."""
    use = use or {}
    if saved.get("rule_set") != {"id": rules["id"], "sha256": rules["sha256"]}:
        return None, "altered-rules"
    recorded = {p.get("kind"): p for p in saved.get("profiles", [])}
    if sorted(recorded) != sorted(KINDS) or len(saved["profiles"]) != len(KINDS):
        return None, "no-profile"
    profiles = {}
    for kind in KINDS:
        pid = use.get(kind, recorded[kind]["id"])
        profile = library.get(pid)
        if profile is None or profile["kind"] != kind:
            return None, "unavailable-profile"
        if pid == recorded[kind]["id"] and profile["sha256"] != recorded[kind]["sha256"]:
            return None, "altered-profile"
        profiles[kind] = profile
    facts, admission = facts_of(saved)
    if facts is None:
        return None, admission
    return read(saved, facts, admission, profiles, rules), "replayed"


def terms_unread(library, bundles):
    """The external terms no snapshot names: every term marked as affecting
    nothing must appear in no fact. Returns the ids that do appear."""
    seen = {str(a) for b in bundles for f in b["inventory"] for a in f[1:]}
    seen |= {str(a) for b in bundles for f in b["report"].get("output", {}).get("passed", []) for a in f[1:]}
    return sorted({t["external"] for p in library.values() for t in p["profile"].get("term", [])
                   if t["affects"] == "none" and t["external"] in seen})


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def plain(value):
    """A value as it reads back from JSON."""
    return json.loads(json.dumps(value))


def main():
    rules = load_rules()
    library, current = load_profiles(rules)
    profiles = {kind: library[current[kind]] for kind in KINDS}

    results = {}
    for name in SNAPSHOTS:
        saved = bundle(name, profiles, rules)
        facts, admission = facts_of(saved)
        require(admission == ("inferred-path" if PATHS[name] == "paste" else "admitted"),
                f"{name}: test report {admission}")
        results[name] = {"bundle": saved, **read(saved, facts, admission, profiles, rules)}

    # Conformance checks
    for name, expected in EXPECTED.items():
        actual = results[name]["status"]
        for kind in KINDS:
            require(actual[kind] == expected[kind], f"{name}: {kind} is {actual[kind]}, not {expected[kind]}")

    # Scoped missing entries (E40-T08). Snapshot D declares the pattern and
    # the read found none: its one entry names the declared inventory and
    # read seq, and the design-system status stays unknown (null). An entry
    # is never a fact: the same snapshot with nothing declared gives the same
    # derivation and statuses, and no design-system atom holds for D.
    for name, result in results.items():
        require([m["path"] for m in result["missing"]] == EXPECTED_MISSING.get(name, []),
                f"{name}: missing entries are {result['missing']}")
        for m in result["missing"]:
            require(m["inventory"] == result["bundle"]["declared"]["inventory"]
                    and m["read_seq"] == result["bundle"]["declared"]["read_seq"]
                    and m["inventory_sha256"] == result["bundle"]["inventory_sha256"],
                    f"{name}: a missing entry does not name its declared inventory and read seq")
            require(result["status"][m["kind"]] is None, f"{name}: {m['kind']} has a status with a missing entry")
        undeclared = copy.deepcopy(result["bundle"])
        undeclared["declared"]["declares"] = []
        undeclared["declared_sha256"] = canon.digest(undeclared["declared"])
        facts, admission = facts_of(undeclared)
        bare = read(undeclared, facts, admission, profiles, rules)
        require(bare["missing"] == [] and bare["status"] == result["status"]
                and bare["derivation"] == result["derivation"], f"{name}: a missing entry changed the run")
    held_d = {tuple(a) for a in results["D"]["derivation"]["held"]}
    require(not any(a[0].startswith("design_system_") for a in held_d),
            "D: a design-system atom holds without the pattern's checked state")

    # A later snapshot revisits D with the pattern's checked state: it names
    # D as its prior, is read at a later seq, drops D's entry and gives the
    # design-system result. D, replayed, keeps its entry as of its own seq.
    later, prior = results["D-later"], results["D"]
    link = later["bundle"]["declared"]["prior"]
    require(link == {"snapshot": "D", "read_seq": prior["bundle"]["declared"]["read_seq"],
                     "sha256": canon.digest(plain(prior["bundle"]))}
            and int(link["read_seq"]) < int(later["bundle"]["declared"]["read_seq"]),
            "D-later does not name D, read earlier, as its prior")
    require(later["missing"] == [] and later["status"]["design-system"] == "review-needed",
            "D-later does not drop D's missing entry and give the result")
    again, code = replay(plain(prior["bundle"]), library, rules)
    require(code == "replayed" and again["missing"] == plain(prior["missing"])
            and again["status"]["design-system"] is None, "D does not keep its missing entry on replay")

    # Every snapshot names the id and sha256 of each profile it used (E40-T07).
    for name, result in results.items():
        require(result["bundle"]["profiles"] == named(profiles) == result["profiles"],
                f"{name}: the snapshot does not name the profiles it used")
    require(terms_unread(library, [r["bundle"] for r in results.values()]) == [],
            "an external term marked as affecting nothing is named by a snapshot")

    # Replay check (E40-T06, E40-T07): a saved bundle, read back from JSON,
    # replays under the profiles and rule set it recorded to the same result.
    for name, result in results.items():
        replayed, code = replay(plain(result["bundle"]), library, rules)
        require(code == "replayed", f"{name}: replay refused, {code}")
        require(plain(replayed) == plain({k: v for k, v in result.items() if k != "bundle"}),
                f"{name}: replay changed the result")

    # Altered and erased inputs (RULE-40-06): each is detected before any run.
    altered = copy.deepcopy(results["B"]["bundle"])
    altered["inventory"][0][1] = "C"
    require(facts_of(altered) == (None, "altered-input"), "an altered inventory fact was not detected")
    forged = copy.deepcopy(results["B"]["bundle"])
    forged["report"]["output"]["passed"].append(["test_submit_refused", API_BASELINE])
    require(facts_of(forged) == (None, "altered-input"), "an altered test report was not detected")
    erased = copy.deepcopy(results["B"]["bundle"])
    erased["report"] = {"erased": True, "output_sha256": erased["report"]["output_sha256"]}
    require(facts_of(erased) == (None, "unavailable"), "an erased report was not reported unavailable")
    redeclared = copy.deepcopy(results["D"]["bundle"])
    redeclared["declared"]["declares"].remove("snapshot_pattern")
    require(facts_of(redeclared) == (None, "altered-input"), "an altered declared inventory was not detected")

    # A changed profile is a new version (E40-T07, task 5). The synthetic
    # 0.2.0 of the design-system profile reads stale guidance as contradicting
    # the requirement. Snapshot B replays under the 0.1.0 it recorded to its
    # old result, and under 0.2.0 to a result that names 0.2.0.
    old = profiles["design-system"]
    new = new_version(old, "0.2.0", [('name = "review-needed"', 'name = "contradicts"')], rules)
    both = {**library, new["id"]: new}
    saved_b = plain(results["B"]["bundle"])
    as_recorded, code = replay(saved_b, both, rules)
    require(code == "replayed" and as_recorded["status"]["design-system"] == "review-needed"
            and as_recorded["profiles"] == saved_b["profiles"], "B does not replay to its old result under 0.1.0")
    under_new, code = replay(saved_b, both, rules, use={"design-system": new["id"]})
    require(code == "replayed" and under_new["status"]["design-system"] == "contradicts",
            "B under the new profile does not give the new reading")
    require({"kind": "design-system", "id": new["id"], "sha256": new["sha256"]} in under_new["profiles"]
            and under_new["profiles"] != saved_b["profiles"], "B under the new profile does not say which it used")
    # The same id with other bytes is not that version: replay refuses it.
    in_place = read_profile(old["text"].replace('name = "review-needed"', 'name = "contradicts"').encode("utf-8"), rules)
    require(replay(saved_b, {**library, old["id"]: in_place}, rules) == (None, "altered-profile"),
            "a profile changed in place was not detected")
    require(replay(saved_b, {k: v for k, v in library.items() if k != old["id"]}, rules)
            == (None, "unavailable-profile"), "a missing profile version was not reported unavailable")

    print(json.dumps({
        "rule_set": {"id": rules["id"], "sha256": rules["sha256"]},
        "profiles": named(profiles),
        "snapshots": results,
        "revisit": {"prior": "D", "later": "D-later", "prior_missing": prior["missing"],
                    "later_missing": later["missing"], "prior_status": prior["status"],
                    "later_status": later["status"]},
        "new_version": {"profile": {"id": new["id"], "sha256": new["sha256"]},
                        "B_as_recorded": as_recorded["status"], "B_under_new": under_new["status"],
                        "B_under_new_profiles": under_new["profiles"]},
    }, indent=2))


if __name__ == "__main__":
    main()
