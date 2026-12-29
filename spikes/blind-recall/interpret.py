"""Compare flat and indexed interpretations on a single complete verified chat cut."""

from collections import defaultdict
from time import perf_counter_ns

import field_links
import intent
import lens_rules
import live_chain
import neutral
import phrasing
import readings


def coordinates(path, named, field):
    # Opaque fields remain intact. A subject label does not turn a place into a name.
    entry = field_links._FIELDS.get(field)
    obj, sep, attr = field.rpartition(" ")
    if entry and entry.attribute:
        obj, attr = entry.object, entry.attribute
    elif not sep or attr not in intent._ATTRIBUTES | {"step", "choice", "stage", "detail"}:
        obj, attr = field, ""
    return ((obj, path[-1] if named and path else None), attr,
            path[:-1] if named else path)


def facts(rows):
    result = []
    for row in rows:
        text = row["text"]
        report = phrasing.read(text)
        if report and readings._literal(text, report):
            triple = coordinates(report["path"], bool(readings._NAMED.search(text)), report["field"])
            result.append((triple + (report["kind"],), row["id"], report))
    return result


def posting_lists(records):
    index = [defaultdict(set) for _ in range(4)]
    for i, (keys, _, _) in enumerate(records):
        for axis, value in zip(index, keys, strict=True):
            axis[value].add(i)
    return index


def lookup(records, triple, index):
    """Keep every competing report type, including negatives, in capture order."""
    if index is None:
        matched = tuple(i for i, (keys, _, _) in enumerate(records) if keys[:3] == triple)
        return (matched,
                tuple(i for i in matched if records[i][0][3] in ("assert", "confirm", "correct")),
                tuple(i for i in matched if records[i][0][3] in ("deny", "doubt", "correct")))
    columns = [axis.get(key, set()) for axis, key in zip(index[:3], triple, strict=True)]
    matching = set.intersection(*columns)
    # The fourth axis separates evidence for the reading from challenges to it.
    # A correction can both support a new value and challenge an old one.
    by_kind = index[3]
    positive = set.union(*(by_kind.get(k, set()) for k in ("assert", "confirm", "correct")))
    contrary = set.union(*(by_kind.get(k, set()) for k in ("deny", "doubt", "correct")))
    if not matching <= positive | contrary:
        raise ValueError("unknown interpretation role")
    return (tuple(sorted(matching)), tuple(sorted(matching & positive)),
            tuple(sorted(matching & contrary)))


def _level(key, source, identity, relation, doubt=False, *, replacement=False, observed=False):
    return dict(key=key, source=source, identity=identity, relation=relation, doubt=doubt,
                replacement=replacement, observed=observed)


def examine(option, positions, records, binding):
    """Interpretation proposes an exact reading. Only the original reader may cite it."""
    path, field = phrasing.ask(option.canonical)
    named = bool(readings._NAMED.search(option.canonical))
    all_rows, support, challenges = positions
    chosen = [records[i] for i in all_rows]
    exact = [(pid, r["kind"], r["value"], r["old"]) for _, pid, r in chosen
             if r["field"] == field and r["path"] == path]
    settled = live_chain.select(exact, [records[i][1] for i in support])
    changed = any(records[i][2]["kind"] == "correct" for i in challenges)
    seen = set()
    linked = True
    for _, kind, value, old in exact:
        if kind == "correct" and old not in seen:
            linked = False
        if kind in ("assert", "confirm", "correct"):
            seen.add(value)
    # A question using the past tense with multiple versions needs a date.
    uncertain = option.historical and (changed or len(seen) > 1)
    levels = [
        _level("subject", bool(chosen), bool(field), bool(path) if named else True),
        _level("attribute", bool(exact), len(exact) == len(chosen), bool(exact)),
        _level("context", bool(exact), all(r["path"] == path for _, _, r in chosen), bool(exact)),
        _level("reading", bool(seen), binding, settled is not None, uncertain or not linked,
               replacement=changed and linked, observed=changed and settled is not None),
    ]
    walk = lens_rules.evaluate(levels, transition=changed)
    return walk["allowed"], walk["traces"]


def evaluate(question, rows):
    keep, forms, skipped = intent.prepare(rows)
    baseline = neutral.compare(question, rows)[1]
    plain = intent.checked(question, keep)
    options = intent.proposals(question, forms)
    # An explicit relation can select one reading. Merely having a value cannot.
    choice = readings.choose(question, keep) if len(options) > 1 else None
    records = facts(keep)
    triples = [coordinates(*_topic(item.canonical)) for item in options]
    start = perf_counter_ns()
    directory = posting_lists(records)
    built = perf_counter_ns()
    flat = [lookup(records, key, None) for key in triples]
    scanned = perf_counter_ns()
    indexed = [lookup(records, key, directory) for key in triples]
    done = perf_counter_ns()
    if flat != indexed:
        raise ValueError("indexed alternatives differ from flat scan")
    expanded = plain
    if not readings.propose(question) and len(options) == 1:
        expanded = intent.checked(options[0].canonical, keep)
    allowed = []
    details = []
    for proposal, hits in zip(options, flat, strict=True):
        valid, traces = examine(proposal, hits, records,
                                len(options) == 1 or choice == proposal.canonical)
        details.append(dict(question=proposal.canonical, matched=len(hits[0]), support=len(hits[1]),
                            challenges=len(hits[2]),
                            passes=len(traces), usable=valid))
        if valid:
            allowed.append((proposal, hits[1]))
    answer = None
    if len(allowed) == 1:
        # Preserve original ambiguity checks even after a reading wins.
        selected, supported = allowed[0]
        answer = expanded
        if answer and (answer["field"] != phrasing.ask(selected.canonical)[1]
                       or answer["evidence"]["id"] not in {records[i][1] for i in supported}):
            raise ValueError("citation outside chosen interpretation")
    return dict(baseline=baseline, prior=plain, expanded=expanded, assertion=answer,
                readings=details, skipped=skipped,
                reports=len(records), buildNs=built-start, scanNs=scanned-built, lookupNs=done-scanned)


def _topic(question):
    path, field = phrasing.ask(question)
    return path, bool(readings._NAMED.search(question)), field
