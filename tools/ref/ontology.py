"""The reference for docs/contracts/ontology.md: mapping traversal, the rule
text a mapping set adds, report admission and projection checks.

Standard library only. Nothing here runs an outside tool or reads the
network: modules, mapping sets and reports arrive as values.
"""

import hashlib

from ref import canon

# The refusal codes, in the contract's order.
ERRORS = (
    "bad-mapping",
    "inferred-path",
    "input-not-pinned",
    "output-hash-mismatch",
    "tool-withdrawn",
    "report-disagrees",
    "module-inconsistent",
    "bad-node",
)

PREDICATES = ("exact", "narrower", "broader", "related")
CURATED = "semapv:ManualMappingCuration"
DIRECTIONS = ("local-to-external", "external-to-local")
CAPTURED = ("hook-capture", "ci-capture")
INFERRED = ("model", "paste")
VALUE_CONSTRAINTS = ("datatype", "in", "pattern", "max-count")
ABSENCE_CONSTRAINTS = ("min-count",)
NODES = tuple(str(n) for n in range(8))
ENGINE = "pneuma-reason/0"


class Refused(ValueError):
    """A refusal with one of ERRORS."""

    def __init__(self, code):
        assert code in ERRORS, code
        super().__init__(code)
        self.code = code


def sha256(text):
    return "sha256:" + hashlib.sha256(text.encode("utf-8")).hexdigest()


def output_hash(output):
    """The SHA-256 of a report output's canonical text."""
    return canon.digest(output)


# ---------------------------------------------------------------------------
# 3. Mapping sets


def check_row(row):
    if row.get("predicate") not in PREDICATES:
        raise Refused("bad-mapping")


def traverse(row, query):
    """The verdict for one row: (kind or None, reason), first match first
    (contract section 3.2). Never reads the row's confidence."""
    check_row(row)
    direction = query["direction"]
    assert direction in DIRECTIONS, direction
    if row["module"] != query["module"]:
        return None, "other-module-version"
    if row["justification"] != CURATED:
        return None, "not-curated"
    if row["predicate"] == "related":
        return None, "related-match"
    allowed = {
        "exact": DIRECTIONS,
        "narrower": ("local-to-external",),
        "broader": ("external-to-local",),
    }[row["predicate"]]
    if direction not in allowed:
        return None, "against-direction"
    if set(row.get("loss", ())) & set(query.get("requires", ())):
        return None, "projection-loss"
    if row["reviewed"] == "yes":
        return "fixed", "reviewed"
    return "default", "curated-unreviewed"


def ends(row, direction):
    """(source predicate, target predicate) of a traversal."""
    if direction == "local-to-external":
        return row["local"], row["external_name"]
    return row["external_name"], row["local"]


def rule_set(name, rows, query, entities, extra=None):
    """The rule set a mapping set adds for a query, as a dict in the rule
    engine's TOML shape, or None when no row gives a rule. `extra` adds
    predicates, rules and overturn conditions of a profile."""
    rules, overturns, keys = [], [], []
    sources, targets = set(), set()
    for row in rows:
        kind, _ = traverse(row, query)
        if kind is None:
            continue
        source, target = ends(row, query["direction"])
        sources.add(source)
        targets.add(target)
        keys.append(row["key"])
        status = "mapping_reviewed" if kind == "fixed" else "mapping_curated"
        rules.append({
            "id": f"map-{row['key']}",
            "kind": kind,
            "head": [target, "?e"],
            "body": [[source, "?e"], [status, row["key"]]],
        })
        if kind == "default":
            overturns.append({
                "id": f"dispute-{row['key']}",
                "targets": [f"map-{row['key']}"],
                "body": [["mapping_disputed", row["key"]]],
            })
    extra = extra or {}
    if not rules and not extra.get("rules"):
        return None
    predicates = []
    for p in sorted(sources - targets):
        predicates.append({"name": p, "args": ["enum:entity"], "origin": "checked"})
    for status in ("mapping_reviewed", "mapping_curated", "mapping_disputed"):
        if keys:
            predicates.append({"name": status, "args": ["enum:mapping"], "origin": "checked"})
    for p in sorted(targets):
        predicates.append({"name": p, "args": ["enum:entity"], "origin": "derived"})
    predicates.extend(extra.get("predicates", ()))
    enums = {"entity": list(entities)}
    if keys:
        enums["mapping"] = sorted(keys)
    return {
        "id": f"pneuma-rules-ontology-{name}/0",
        "engine": ENGINE,
        "limits": {"max_facts": 64, "max_candidates": 64, "max_held": 64},
        "enums": enums,
        "predicate": predicates,
        "rule": rules + list(extra.get("rules", ())),
        "overturn": overturns + list(extra.get("overturns", ())),
    }


def _q(value):
    assert isinstance(value, str) and '"' not in value and "\\" not in value, value
    return f'"{value}"'


def _list(values):
    return "[" + ", ".join(_list(v) if isinstance(v, list) else _q(v) for v in values) + "]"


def toml_lines(rs):
    """A rule set's TOML text, one line per string."""
    lines = [f"id = {_q(rs['id'])}", f"engine = {_q(rs['engine'])}", "", "[limits]"]
    lines += [f"{k} = {v}" for k, v in rs["limits"].items()]
    lines += ["", "[enums]"]
    lines += [f"{k} = {_list(v)}" for k, v in rs["enums"].items()]
    for p in rs["predicate"]:
        lines += ["", "[[predicate]]", f"name = {_q(p['name'])}", f"args = {_list(p['args'])}",
                  f"origin = {_q(p['origin'])}"]
    for r in rs["rule"]:
        lines += ["", "[[rule]]", f"id = {_q(r['id'])}", f"kind = {_q(r['kind'])}",
                  f"head = {_list(r['head'])}", f"body = {_list(r['body'])}"]
    for o in rs["overturn"]:
        lines += ["", "[[overturn]]", f"id = {_q(o['id'])}", f"targets = {_list(o['targets'])}",
                  f"body = {_list(o['body'])}"]
    return lines


# ---------------------------------------------------------------------------
# 4. Reports


def admit(report, context):
    """Admit a report (contract section 4.1). Returns what it yields:
    {"facts", "missing", "unsatisfiable"}; raises Refused."""
    if report["path"] not in CAPTURED:
        assert report["path"] in INFERRED, report["path"]
        raise Refused("inferred-path")
    if not set(report["inputs"]) <= set(context["pinned"]):
        raise Refused("input-not-pinned")
    if output_hash(report["output"]) != report["output_sha256"]:
        raise Refused("output-hash-mismatch")
    if f"{report['tool']}@{report['tool_version']}" in context.get("withdrawn", ()):
        raise Refused("tool-withdrawn")
    for earlier in context.get("earlier", ()):
        if ((earlier["tool"], earlier["tool_version"], sorted(earlier["inputs"]))
                == (report["tool"], report["tool_version"], sorted(report["inputs"]))
                and earlier["output_sha256"] != report["output_sha256"]):
            raise Refused("report-disagrees")
    out = report["output"]
    kind = report["kind"]
    if kind == "consistency" and out["consistent"] != "yes":
        raise Refused("module-inconsistent")
    facts, missing, unsatisfiable = [], [], []
    if kind == "entailment":
        facts = [list(e) for e in out["entailments"]]
    elif kind == "test-run":
        facts = [list(a) for a in out["passed"]]
    elif kind == "conformance":
        for r in out["results"]:
            if r["constraint"] in VALUE_CONSTRAINTS:
                facts.append(["shape_violation", r["focus"]])
            else:
                assert r["constraint"] in ABSENCE_CONSTRAINTS, r["constraint"]
                missing.append({"focus": r["focus"], "path": r["path"],
                                "inventory": context["inventory"], "read_seq": context["read_seq"]})
    elif kind == "coherence":
        unsatisfiable = sorted(out["unsatisfiable"])
    else:
        assert kind == "consistency", kind
    return {"facts": sorted(facts), "missing": missing, "unsatisfiable": unsatisfiable}


def not_applicable(claims, unsatisfiable):
    """The claims that use an unsatisfiable class: each claim is
    {"key", "classes"}."""
    bad = set(unsatisfiable)
    return sorted(c["key"] for c in claims if bad & set(c["classes"]))


# ---------------------------------------------------------------------------
# 5. Projections


def check_projection(projection):
    """A projection maps predicates to node positions "0" to "7"."""
    for node in projection.values():
        if node not in NODES:
            raise Refused("bad-node")
