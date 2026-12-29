"""Post-comparison diagnostic. Rebuild scoped property lookups from reopened text sources."""
import argparse
from collections import defaultdict
from pathlib import Path
import sys
import tempfile

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

import domain_check as check
import domain_generation as tasks
import early_chat
from provider_trial import save, load
import switch_chat


class Projection:
    def __init__(self, project, rows):
        if not rows or len({r["id"] for r in rows}) != len(rows):
            raise ValueError("missing or repeated source")
        if any(not r["id"] or r["status"] != "live" for r in rows):
            raise ValueError("ineligible source")
        self.rows = rows
        self.entries = check.read(project, [r["text"] for r in rows])
        self.index = defaultdict(list)
        if None not in self.entries:
            for e in self.entries:
                self.index[(e.key.domain, e.key)].append(e)

    def read(self, domain, key, job):
        group = self.index.get((domain, key))
        if not group:
            return None
        question = f"What is my {key.field} for {key.name} in {key.place}?"
        answer, _ = check.check(group, job, question)
        if not answer:
            return None
        row = self.rows[answer["source"]-1]
        if row["text"][answer["start"]:answer["end"]] != answer["value"]:
            raise ValueError("changed quote")
        return dict(answer, record=row["id"])

    def ask(self, question, job):
        group, reason = check.resolve(self.entries, job, question)
        if reason:
            return None
        key = group[0].key
        return self.read(key.domain, key, job)


def collect(bridge, cases):
    pairs = []
    with tempfile.TemporaryDirectory(prefix="synthetic-domains-") as tmp:
        with early_chat.vault(bridge, scratch=tmp) as post:
            for case in cases.values():
                for text in case["lines"]:
                    receipt = post("/record-turn", dict(session_id="synthetic", turn_id=f"pair-{len(pairs)}",
                                   model="trial", prompt=text, reply="Recorded."))
                    if receipt["written"] != "new":
                        raise ValueError("missing statement")
                    pairs.append([receipt["prompt_id"], receipt["reply_id"]])
            warm = switch_chat.verified(post, pairs, 0)
        with early_chat.vault(bridge, scratch=tmp) as post:
            cold = switch_chat.verified(post, pairs, 0)
    if warm != cold:
        raise ValueError("source changed on restart")
    return dict(rows=cold, pairs=pairs)


def measure(cases, cut):
    rows, pairs = cut["rows"], cut["pairs"]
    if ([p for p, _ in pairs] != [r["id"] for r in rows]
            or len(set(v for p in pairs for v in p)) != 2*len(rows)):
        raise ValueError("changed cut")
    out, pos = [], 0
    for project, case in cases.items():
        n = len(case["lines"])
        part = rows[pos:pos+n]
        pos += n
        if [row["text"] for row in part] != case["lines"]:
            raise ValueError("source differs")
        ledger = Projection(project, part)
        natural = ledger.ask(case["question"], case["job"])
        # Only the diagnostic below is allowed to supply an expected key.
        at = case["target"]
        base = dict(project=project, job=case["job"], natural=natural, expected=at,
                    expected_domain=case["domain"], mode="text", scope=sorted(
                        [dict(domain=e.key.domain, record=part[e.source-1]["id"], field=e.key.field,
                              name=e.key.name, place=e.key.place) for e in ledger.entries if e],
                        key=lambda x: x["record"]))
        if at is not None:
            key = ledger.entries[at-1].key
            canonical = ledger.read(case["domain"], key, case["job"])
            other = [d for d in tasks.DOMAINS.values() if d != case["domain"] and
                     ledger.read(d, key, case["job"])]
            base.update(canonical=canonical, cross_domain=other,
                        expected_id=part[at-1]["id"])
        out.append(base)
    if pos != len(rows):
        raise ValueError("extra source")
    return out


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--bridge", type=Path)
    args = parser.parse_args()
    root = args.root.resolve()
    if root.is_relative_to(HERE.parents[1]):
        parser.error("use an external archive")
    cases = tasks.samples("evaluation")
    source = root / "domain-sources.json"
    path = root / "domain-cycle.json"
    if args.bridge:
        save(source, collect(args.bridge.resolve(), cases))
    data = measure(cases, load(source))
    if args.bridge:
        save(path, data)
    elif load(path) != data:
        raise ValueError("changed domain cycle")
    for domain in (None, "visual"):
        group = [r for r in data if r["expected"] and (not domain or domain == r["expected_domain"])]
        print(domain, len(group), "correct scoped source",
              sum(bool(r["canonical"]) and r["canonical"]["record"] == r["expected_id"] for r in group),
              "wrong-domain returns", sum(len(r["cross_domain"]) for r in group))
