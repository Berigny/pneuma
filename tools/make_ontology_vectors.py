#!/usr/bin/env python3
"""Generate spikes/vectors/ontology/ from docs/contracts/ontology.md.

The contract is the source; tools/ref/ontology.py is its reference. Before
anything is written this script asserts each case's outcome, that every
generated rule set loads and passes the rule checker with no lint, and that
no generated rule text holds a mapping's confidence.

    python3 tools/make_ontology_vectors.py           write the files
    python3 tools/make_ontology_vectors.py --check   fail if a fresh run differs

All modules, mapping sets and reports are synthetic, with fictional IRIs.
There are no checks against CER for this contract.
"""

import sys

from ref import ontology, reason, run
from ref.ontology import CURATED, Refused

ABOUT = "docs/contracts/ontology.md"
V1, V2 = "mod:synthetic-docs/1", "mod:synthetic-docs/2"
RECEIPT, APPROVED = "entity:RECEIPT-2026-Q1", "entity:APPROVED-REF-42"
ENTITIES = (RECEIPT, APPROVED)
MODULE_HASH = ontology.sha256("synthetic module: ex:Document is a subclass of ex:Record\n")
INVENTORY_HASH = ontology.sha256("synthetic inventory: two entities\n")
UP, DOWN = "local-to-external", "external-to-local"
CONFIDENCE = "0.99"


def require(condition, message):
    if not condition:
        raise SystemExit(f"ontology: {message}")


def row(key, predicate, module=V2, justification=CURATED, reviewed="yes", loss=(), confidence=None):
    r = {"key": key, "local": "document_entity", "predicate": predicate, "external": "ex:Document",
         "external_name": "x_document", "module": module, "justification": justification,
         "reviewed": reviewed, "loss": list(loss)}
    if confidence is not None:
        r["confidence"] = confidence
    return r


def fact(*parts):
    return list(parts)


def held_runs(lines, snapshots):
    """Load, check and run a rule set's text over each snapshot."""
    rs = reason.parse_toml("\n".join(lines) + "\n")
    lints = reason.check(rs)
    require(lints == [], f"generated rule set has lints: {lints}")
    cs = reason.compile_set(rs)
    return {name: [list(a) for a in reason.run(cs, [tuple(f) for f in facts]).held()]
            for name, facts in snapshots.items()}


def mapping_case(name, rows, query, snapshots, want_verdicts, want_held):
    verdicts = []
    for r in rows:
        kind, reason_ = ontology.traverse(r, query)
        verdicts.append({"key": r["key"], "rule": kind, "reason": reason_})
    require([(v["rule"], v["reason"]) for v in verdicts] == want_verdicts, f"{name}: verdicts {verdicts}")
    rs = ontology.rule_set(name.lower(), rows, query, ENTITIES)
    lines = None if rs is None else ontology.toml_lines(rs)
    held = None if lines is None else held_runs(lines, snapshots)
    require(held == want_held, f"{name}: held {held}")
    if lines is not None:
        require(not any(CONFIDENCE in line for line in lines), f"{name}: confidence in rule text")
    return {"name": name, "input": {"rows": rows, "query": query, "snapshots": snapshots},
            "expect": {"verdicts": verdicts, "rules": lines, "held": held}}


def mappings():
    up = {"direction": UP, "module": V2}
    down = {"direction": DOWN, "module": V2}
    doc = fact("document_entity", RECEIPT)
    ext = fact("x_document", RECEIPT)
    rev = fact("mapping_reviewed", "m1")
    cur = fact("mapping_curated", "m1")
    dis = fact("mapping_disputed", "m1")
    cases = [
        mapping_case("N1-exact-up", [row("m1", "exact")], up, {"s": [doc, rev]},
                     [("fixed", "reviewed")], {"s": [ext]}),
        mapping_case("N2-exact-down", [row("m1", "exact")], down, {"s": [ext, rev]},
                     [("fixed", "reviewed")], {"s": [doc]}),
        mapping_case("N3-narrower-up", [row("m1", "narrower")], up, {"s": [doc, rev]},
                     [("fixed", "reviewed")], {"s": [ext]}),
        mapping_case("N4-narrower-down", [row("m1", "narrower")], down, {"s": [ext, rev]},
                     [(None, "against-direction")], None),
        mapping_case("N5-broader-down", [row("m1", "broader")], down, {"s": [ext, rev]},
                     [("fixed", "reviewed")], {"s": [doc]}),
        mapping_case("N6-related", [row("m1", "related")], up, {"s": [doc, rev]},
                     [(None, "related-match")], None),
        mapping_case("N7-lexical", [row("m1", "exact", justification="semapv:LexicalMatching")], up,
                     {"s": [doc, rev]}, [(None, "not-curated")], None),
        mapping_case("N8-similarity",
                     [row("m1", "exact", justification="semapv:SemanticSimilarityThresholdMatching",
                          confidence=CONFIDENCE),
                      row("m2", "exact", confidence=CONFIDENCE)],
                     up, {"s": [doc, fact("mapping_reviewed", "m2")]},
                     [(None, "not-curated"), ("fixed", "reviewed")], {"s": [ext]}),
        mapping_case("N9-unreviewed-disputed", [row("m1", "exact", reviewed="no")], up,
                     {"before": [doc, cur], "disputed": [doc, cur, dis]},
                     [("default", "curated-unreviewed")], {"before": [ext], "disputed": []}),
        mapping_case("N10-retracted-restored", [row("m1", "exact")], up,
                     {"reviewed": [doc, rev], "retracted": [doc], "restored": [doc, rev]},
                     [("fixed", "reviewed")], {"reviewed": [ext], "retracted": [], "restored": [ext]}),
        mapping_case("N11-earlier-module", [row("m1", "exact", module=V1)], up, {"s": [doc, rev]},
                     [(None, "other-module-version")], None),
        mapping_case("N12-requires-lost", [row("m1", "narrower", loss=["existential-restriction"])],
                     {**up, "requires": ["existential-restriction"]}, {"s": [doc, rev]},
                     [(None, "projection-loss")], None),
        mapping_case("N12-requires-kept", [row("m1", "narrower", loss=["existential-restriction"])],
                     up, {"s": [doc, rev]}, [("fixed", "reviewed")], {"s": [ext]}),
    ]
    bad = row("m1", "close")
    try:
        ontology.traverse(bad, up)
        require(False, "N13: an unknown predicate was traversed")
    except Refused as e:
        code = e.code
    require(code == "bad-mapping", f"N13: {code}")
    cases.append({"name": "N13-unknown-predicate", "input": {"rows": [bad], "query": up}, "error": code})
    return cases


def report(kind, output, path="hook-capture", tool="example-reasoner", version="1.0.0", inputs=None,
           output_sha256=None):
    return {"tool": tool, "tool_version": version, "kind": kind, "path": path,
            "inputs": list(inputs if inputs is not None else [MODULE_HASH, INVENTORY_HASH]),
            "output_sha256": output_sha256 or ontology.output_hash(output), "output": output}


CONTEXT = {"pinned": [MODULE_HASH, INVENTORY_HASH], "withdrawn": [], "earlier": [],
           "inventory": "inventory:synthetic-1", "read_seq": "12"}

PROFILE = {
    "predicates": [
        {"name": "record_present", "args": ["enum:entity"], "origin": "checked"},
        {"name": "shape_violation", "args": ["enum:entity"], "origin": "checked"},
        {"name": "accepted", "args": ["enum:entity"], "origin": "derived"},
    ],
    "rules": [{"id": "accept-record", "kind": "default", "head": ["accepted", "?e"],
               "body": [["record_present", "?e"]]}],
    "overturns": [{"id": "shape-violation", "targets": ["accept-record"],
                   "body": [["shape_violation", "?e"]]}],
}

ENTAILMENT_PROFILE = {
    "predicates": [
        {"name": "x_document", "args": ["enum:entity"], "origin": "checked"},
        {"name": "evidence_document", "args": ["enum:entity"], "origin": "derived"},
    ],
    "rules": [{"id": "document-is-evidence", "kind": "fixed", "head": ["evidence_document", "?e"],
               "body": [["x_document", "?e"]]}],
    "overturns": [],
}


def admitted_case(name, rep, context, profile=None, before=None, claims=None, want=None):
    out = ontology.admit(rep, context)
    expect = dict(out)
    if claims is not None:
        expect["not_applicable"] = ontology.not_applicable(claims, out["unsatisfiable"])
    inp = {"report": rep, "context": context}
    if claims is not None:
        inp["claims"] = claims
    if profile is not None:
        rs = ontology.rule_set(name.lower(), [], None, ENTITIES, extra=profile)
        lines = ontology.toml_lines(rs)
        snapshots = {"before": before or [], "after": (before or []) + out["facts"]}
        inp["snapshots"] = snapshots
        expect["rules"] = lines
        expect["held"] = held_runs(lines, snapshots)
    if want is not None:
        want(expect)
    return {"name": name, "input": inp, "expect": expect}


def refused_case(name, rep, context, code):
    try:
        ontology.admit(rep, context)
        require(False, f"{name}: admitted")
    except Refused as e:
        require(e.code == code, f"{name}: {e.code}")
    return {"name": name, "input": {"report": rep, "context": context}, "error": code}


def reports():
    entail = {"entailments": [["x_document", RECEIPT]]}
    present = [fact("record_present", RECEIPT), fact("record_present", APPROVED)]

    def h1(expect):
        require(expect["facts"] == [["x_document", RECEIPT]], "H1 facts")
        require(expect["held"]["after"] == [["evidence_document", RECEIPT]], "H1 held")

    def h7(expect):
        require(expect["facts"] == [["shape_violation", APPROVED]] and expect["missing"] == [], "H7 facts")
        require(expect["held"]["after"] == [["accepted", RECEIPT]], "H7 held")

    def h8(expect):
        require(expect["facts"] == [] and len(expect["missing"]) == 1, "H8 missing")
        require(expect["held"]["after"] == expect["held"]["before"], "H8 absence overturned a default")

    def h11(expect):
        require(expect["facts"] == [["test_draft_ok", "api:example/1.0.0"]], "H11 facts")

    def h10(expect):
        require(expect["not_applicable"] == ["claim-uses-impossible"], "H10 not applicable")

    earlier = report("entailment", {"entailments": [["x_document", APPROVED]]})
    return [
        admitted_case("H1-entailment", report("entailment", entail), CONTEXT, ENTAILMENT_PROFILE, [], want=h1),
        refused_case("H2-model", report("entailment", entail, path="model"), CONTEXT, "inferred-path"),
        refused_case("H2-paste", report("entailment", entail, path="paste"), CONTEXT, "inferred-path"),
        refused_case("H3-unpinned",
                     report("entailment", entail, inputs=[MODULE_HASH, ontology.sha256("unpinned\n")]),
                     CONTEXT, "input-not-pinned"),
        refused_case("H4-hash",
                     report("entailment", entail, output_sha256=ontology.sha256("other output\n")),
                     CONTEXT, "output-hash-mismatch"),
        refused_case("H5-withdrawn", report("entailment", entail),
                     {**CONTEXT, "withdrawn": ["example-reasoner@1.0.0"]}, "tool-withdrawn"),
        refused_case("H6-disagrees", report("entailment", entail), {**CONTEXT, "earlier": [earlier]},
                     "report-disagrees"),
        admitted_case("H7-value-violation",
                      report("conformance", {"results": [{"focus": APPROVED, "path": "ex:issued",
                                                          "constraint": "datatype"}]},
                             tool="example-validator"),
                      CONTEXT, PROFILE, present, want=h7),
        admitted_case("H8-absence",
                      report("conformance", {"results": [{"focus": APPROVED, "path": "ex:issuer",
                                                          "constraint": "min-count"}]},
                             tool="example-validator"),
                      CONTEXT, PROFILE, present, want=h8),
        refused_case("H9-inconsistent", report("consistency", {"consistent": "no"}), CONTEXT,
                     "module-inconsistent"),
        admitted_case("H10-unsatisfiable", report("coherence", {"unsatisfiable": ["ex:ImpossibleClass"]}),
                      CONTEXT,
                      claims=[{"key": "claim-uses-impossible", "classes": ["ex:ImpossibleClass"]},
                              {"key": "claim-uses-document", "classes": ["ex:Document"]}],
                      want=h10),
        admitted_case("H11-test-run",
                      report("test-run", {"passed": [["test_draft_ok", "api:example/1.0.0"]]},
                             path="ci-capture", tool="example-test-runner"),
                      CONTEXT, want=h11),
    ]


def projections():
    query = {"direction": UP, "module": V2}
    rows = [row("m1", "exact")]
    snapshots = {"s": [fact("document_entity", RECEIPT), fact("mapping_reviewed", "m1")]}
    first = {"document_entity": "0", "x_document": "1"}
    moved = {"document_entity": "0", "x_document": "2"}
    held = []
    for p in (first, moved):
        ontology.check_projection(p)
        lines = ontology.toml_lines(ontology.rule_set("j1", rows, query, ENTITIES))
        held.append(held_runs(lines, snapshots))
    require(held[0] == held[1], "J1: moving an assertion changed what holds")
    cases = [{"name": "J1-moved", "input": {"projections": [first, moved], "rows": rows, "query": query,
                                            "snapshots": snapshots},
              "expect": {"held": held}}]
    for name, node in (("J2-prime", "11"), ("J2-code", "b0.p2")):
        p = {"document_entity": node}
        try:
            ontology.check_projection(p)
            require(False, f"{name}: accepted")
        except Refused as e:
            require(e.code == "bad-node", f"{name}: {e.code}")
        cases.append({"name": name, "input": {"projection": p}, "error": "bad-node"})
    return cases


def envelope(section, cases):
    return {"about": f"{ABOUT} section {section}", "contract": "ontology", "version": "1", "cases": cases}


def build():
    return {
        "mappings.json": envelope(3, mappings()),
        "reports.json": envelope(4, reports()),
        "projections.json": envelope(5, projections()),
    }


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], "ontology", build, errors=ontology.ERRORS))
