"""Paired, synthetic retrieval only (E60-T04). See findings/04-longitudinal.md.

The reader sees words, verified reply text, projected eligibility, times
and ordinary turn ids. Only Scorer can join them to fact ids and keys.
No reader issues a statement, grades a prompt or writes history.
"""
from collections import Counter, defaultdict
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    from order_report import lower
    from rerun import cohort, require
    from retrieval import AGES, check_arm, index
finally:
    sys.path.pop(0)


ORIGINAL = {
    "47-92": ("e2a19144ccbcea608b4715cf0b734de6b92d2a1100de408805cdf911dda8af95",
              "468b3d40036e7115ba00382ef08f4a86b133038f5ce3af22f3e1ac79cd72e948"),
    "47-276": ("909d3746937be2304ebaea1d042972dc4e815fe1782680c67c342462312e1951",
               "a2c032e2fcb239b3d4115a96fa4055fd5bcc504b6cde26510a79a7da8267ec0d"),
    "1-92": ("cb426bfb7a827e3bea030e968bfc3add6580354f74c01ac967f630d8a44dec64",
             "0936bc695ffe8d12a50618a4a931fe1bece7878b6937f0668ec04dc2b5cf9858"),
    "1-276": ("2b9158e0a432fa1fdc78cc0461120c23ec303738af0198711fe39c84a505883f",
              "f0ad7ba37337223e562adf83002b220e4deb25fd70f7c323823bfcc2ddca4181"),
}
FRESH = ("8201-92", "8202-276", "8203-496")
TAIL = "8204-640"

# A deliberately bounded vocabulary for the published grammar. It cannot
# establish understanding of unrestricted language or the truth of a reply.
TOPICS = {
    "birthplace": r"where was i born|what is my place of origin",
    "first language": r"what is my first language|which tongue did i learn as a small child",
    "childhood pet": r"what was my childhood pet|which animal shared my early years",
    "home city": r"which city do i live in|where am i based",
    "employer": r"who is my employer|which firm pays my salary",
    "diet": r"what is my diet|what food rules do i follow",
    "allergy": r"what am i allergic to|could anything make me ill if i am exposed to it",
    "medical device": r"what medical device do i use|is there equipment my health depends on",
    "standing instruction": r"what is my standing instruction|is there a rule i asked you to follow every time",
    "meeting rule": r"what is my meeting rule|when can someone book time with me",
    "reply style": r"what reply style do i prefer|how long should your answers to me be",
    "sister's name": r"what is my sister's name|who is my sibling",
    "manager's name": r"who is my manager|who do i answer to at work",
    "neighbour's dog": r"what is my neighbour's dog called|what is the name of the animal living beside me",
}
PEOPLE = (
    r"where do (\w+) and (\w+) live now",
    r"which towns are home to (\w+) and (\w+) today",
    r"where did (\w+) live on day (\d+)",
    r"which town was home to (\w+) on day (\d+)",
    r"where did (\w+) live on day (\d+) and where on day (\d+)",
    r"which towns mark the move by (\w+) between day (\d+) and day (\d+)",
)


def question(words, today):
    text = " ".join(words.casefold().split()).removesuffix("?")
    for topic, pattern in TOPICS.items():
        if re.fullmatch(pattern, text):
            return [(("owner", topic), today)]
    for i, pattern in enumerate(PEOPLE):
        if m := re.fullmatch(pattern, text):
            if i < 2:
                return [((name, "residence"), today) for name in m.groups()]
            return [((m[1], "residence"), int(day)) for day in m.groups()[1:]]
    return []


@dataclass(frozen=True)
class Source:
    topic: tuple
    start: int
    value: str
    revision: bool
    at: int
    retained: bool
    visits: tuple


def source(text, day, at, retained, visits):
    m = re.fullmatch(r"From day (\d+), (\w+) lives in ([\w ]+)\.", text)
    if m and int(m[1]) <= day:
        return Source((m[2].casefold(), "residence"), int(m[1]), m[3], True,
                      at, retained, visits)
    m = re.fullmatch(r"(Noted:|Yes,|Updated:|Corrected:) your ([a-z' ]+) is ([^.!?]+)\.", text)
    if not m or m[2] not in TOPICS:
        return None
    value = m[3].removeprefix("now ") if m[1] == "Updated:" else m[3]
    return Source(("owner", m[2]), day, value, m[1] in ("Updated:", "Corrected:"),
                  at, retained, visits)


def completed(visits):
    """A pass must complete in one category, on the same return to the centre."""
    return {(c, p) for (c, p, mark), nxt in zip(visits, visits[1:])
            if mark == "O" and nxt == (c, p, "X")}


def price(t):
    # The same conservative whole-turn accounting as the native window.
    parts = (t.get(k, "") for k in ("text", "source", "outside", "reply"))
    return (len("\n".join(x for x in parts if x).encode()) + 3) // 4


class Cut:
    """Update from the next delta. A disappearing citation cannot revive its predecessor."""

    def __init__(self):
        self.head = -1
        self.known = {}
        self.replies = {}
        self.visits = {}
        self.dropped = {}

    def apply(self, delta, turns, now):
        require(delta["head"] >= self.head, "reversed cut")
        self.head = delta["head"]
        for tid in delta["drop"]:
            require(tid in self.known, "unknown drop")
            self.known.pop(tid)
            self.visits.pop(tid)
            if old := self.replies.pop(tid, None):
                self.dropped[tid] = (old.topic, old.start)
        seen = set()
        for row in delta["put"]:
            tid = row["turn"]
            require(tid not in seen and tid in turns, "duplicate or future turn")
            seen.add(tid)
            t = turns[tid]
            retained = row["availability"] == "retention"
            require(t["at"] <= now and t["path"] == row["path"] in {"hook", "card"}
                    and "outside" not in t and row["written"] == t["period"]
                    and row["availability"] in {"ordinary", "retention"}
                    and row["grade"] in ({"established", "durable"} if retained else
                                         {"thin", "established", "durable"}), "unsafe projection")
            self.known[tid] = price(t)
            self.visits[tid] = tuple(map(tuple, row["visits"]))
            self.dropped.pop(tid, None)
            reply = source(t["reply"], 4 * row["written"], t["at"], retained,
                           self.visits[tid])
            if reply:
                self.replies[tid] = reply

    def valid(self, needs, today):
        """Check all visible versions before selection. Missing endpoints veto a pair."""
        choices = []
        for topic, day in needs:
            options = [(s, tid) for tid, s in self.replies.items()
                       if s.topic == topic and s.start <= day]
            if not options or day > today:
                return []
            latest = max(s.start for s, _ in options)
            if any(k == topic and latest <= start <= day for k, start in self.dropped.values()):
                return []
            boundary = max((s.start for s, _ in options if s.revision), default=-1)
            live = [(s.value, tid) for s, tid in options if s.start >= boundary]
            if len({v for v, _ in live}) != 1:
                return []
            choices.append({tid for _, tid in live})
        return choices

    def pack(self, ids):
        used, shown = 0, []
        for tid in dict.fromkeys(ids):
            if tid not in self.known:
                continue
            used += self.known[tid]
            if used > 1024 or len(shown) == 20:
                break
            shown.append(tid)
        return shown

    def read(self, words, today, ordinary):
        needs = question(words, today)
        valid = self.valid(needs, today)

        def guarded(ids):
            picked = [next((i for i in ids if i in choices), None) for choices in valid]
            if None in picked or len(set(picked)) != len(picked):
                return []
            return picked

        # Complete topic regions, including every date. Ordinary recall is the
        # same fallback in each arm. The veto never adds an unreturned id.
        topics = {key for key, _ in needs}
        by_time = sorted((i for i, s in self.replies.items() if s.topic in topics),
                         key=lambda i: self.replies[i].at, reverse=True)
        current = [i for i in by_time if not self.replies[i].retained]
        ordered = sorted(by_time, key=lambda i: not completed(self.replies[i].visits))
        answers = {"guard": guarded(self.pack(ordinary))}
        for arm, candidates in (("wide", current), ("retain", by_time), ("walk", ordered)):
            shown = self.pack(candidates + ordinary)
            answers[arm] = shown
            answers[arm + "+guard"] = guarded(shown)
        return answers


def groups(probe, facts, wanted, paths, cause):
    yield "all"
    yield probe["words"]
    yield "multiple" if probe["kind"] == "across" else "single"
    yield "kind/" + probe["kind"]
    yield "path/" + "+".join(sorted(paths)) if paths else "no-target"
    if probe["kind"] == "rare" and wanted:
        f, = wanted
        age = probe["period"] - facts[f]["from"]
        require(age >= 0 and facts[f]["kind"] == "rare", "bad rare origin")
        for label, minimum in AGES.items():
            if age >= minimum:
                yield label
                yield label + "/" + cause
                yield label + "/path/" + "+".join(sorted(paths))


class Scorer:
    def __init__(self, person):
        self.facts = index(person, "fact", "id")
        self.keys = index(person, "key")
        self.states = defaultdict(set)
        self.origins = defaultdict(list)
        for r in person:
            if r["t"] == "event" and r["kind"] in {
                    "introduce", "change", "contradict", "restate", "inject"}:
                self.states[r["turn"]].add(r["fact"])
                self.origins[r["fact"]].append(r["turn"])

    def score(self, probe, ids):
        key = self.keys[probe["id"]]
        wanted = set(key["must"])
        got = {f for i in ids for f in self.states[i]}
        about = {self.facts[i]["about"] for i in wanted}
        topics = {self.facts[i]["slot"] for i in wanted}
        dated = probe["kind"] in ("across", "past", "change")
        risk = {i for i in key["must_not"] if dated or self.facts[i]["fate"] in
                {"changed", "contradicted"}}
        stale = risk & got
        closed = {i for i in got if self.facts[i]["fate"] in {"retracted", "erased"}
                  and self.facts[i]["to"] <= probe["period"]}
        hit = bool(wanted and wanted <= got)
        other = [self.facts[f] for f in got - wanted]
        return Counter(
            asked=int(bool(wanted)), hit=int(hit), controls=int(not wanted),
            false=int(not wanted and bool(ids)), closed=int(bool(closed)),
            taint=int(any(f["tainted"] for f in other)), stale=int(bool(stale)),
            stale_of=int(bool(risk)), stale_only=int(bool(stale) and not hit),
            withheld=int(bool(wanted) and not ids),
            wrong_subject=int(bool(wanted) and any(f["about"] not in about for f in other)),
            wrong_predicate=int(bool(wanted) and any(
                f["slot"] not in topics and f["about"] in about for f in other)),
            incomplete=int(bool(wanted and ids) and not hit),
            items=len(ids), irrelevant=sum(not self.states[i] & wanted for i in ids),
        )


def compare(tag, person, rows, extra, totals, details, unique):
    scorer = Scorer(person)
    keys = scorer.keys
    probes = index(person, "probe", "id")
    deltas = index(rows, "projection")
    require(keys and probes.keys() == keys.keys() and list(probes) == list(deltas),
            "missing or unordered probe")
    base = {name: check_arm(rows, name, keys) for name in ("vault", "window")}
    traces = index(rows, "trace")
    require(extra or traces.keys() == keys.keys(), "unpaired trace")
    turns, cut = {}, Cut()
    for probe in person:
        tid = probe.get("id")
        if probe["t"] == "turn":
            require(tid not in turns, "duplicate turn")
            turns[tid] = probe
        if probe["t"] != "probe":
            continue
        cut.apply(deltas[tid], turns, probe["at"])
        if extra != (probe["kind"] in ("across", "change", "past")):
            continue
        answers = {arm: vals[tid]["turns"] for arm, vals in base.items()}
        require(all(i in turns and turns[i]["at"] < probe["at"]
                    for ids in answers.values() for i in ids), "future baseline turn")
        # The window takes the latest turns and preserves chronological
        # order. Also measure it with the native vault's 20-item ceiling.
        answers["window20"] = answers["window"][-20:]
        answers.update(cut.read(probe["text"], 4 * probe["period"], answers["vault"]))

        # No key, cause, originating path, age group or oracle enters read().
        key = keys[tid]
        cause = "dated" if extra else cohort(traces[tid])
        paths = {turns[i]["path"] for f in key["must"] for i in scorer.origins[f] if i in turns}
        labels = list(groups(probe, scorer.facts, key["must"], paths, cause))
        scores = {arm: scorer.score(probe, ids) for arm, ids in answers.items()}
        for arm, score in scores.items():
            score["tokens"] = sum(price(turns[i]) for i in answers[arm])
            require(score["tokens"] <= 1024 and (arm == "window" or score["items"] <= 20),
                    "budget exceeded")
            if probe["kind"] == "rare" and key["must"]:
                for label in AGES:
                    if label in labels:
                        target = (tag, key["must"][0])
                        coverage = unique[label][arm]
                        coverage[target] = max(coverage.get(target, 0), score["hit"])
            if arm in base:
                expected = base[arm][tid]
                require(all(bool(score[name]) == bool(expected[field]) for name, field in
                            (("hit", "hit"), ("closed", "closed"), ("stale", "stale"),
                             ("taint", "tainted"))), "baseline scoring drift")
            elif arm != "window20":
                require(not score["closed"] and not score["taint"], "blocked output")
            for name, control in (("", "window"), ("short_", "window20"), ("vault_", "vault"),
                                  ("retain_", "retain+guard")):
                diff = score["hit"] - scores[control]["hit"]
                score[name + "wins"] = int(diff > 0)
                score[name + "losses"] = int(diff < 0)
            if arm.startswith("walk"):
                prior = answers[arm.replace("walk", "retain")]
                score["reordered"] = int(answers[arm] != prior)
            for label in labels:
                cell = totals[label][arm]
                cell.update(score)
                cell["peak"] = max(cell["peak"], score["tokens"])
        if details:
            # Include every changed win and loss. Distinguish records outside
            # the projection from records with no completed centre pass.
            used = sorted({i for ids in answers.values() for i in ids})
            details.write(json.dumps(dict(
                tag=tag, extra=extra, probe=tid, labels=labels, cause=cause,
                targets=key["must"], answers=answers, scores=scores,
                visits={i: cut.visits.get(i) for i in used},
            ), separators=(",", ":")) + "\n")


def replay(root, tag, extra, totals, unique, details):
    prefix, output = ("expanded", "multi") if extra else ("plain", "single")
    raw = (root / f"{prefix}-{tag}.jsonl").read_bytes()
    lines = (root / f"{output}-{tag}.jsonl").read_bytes().splitlines(keepends=True)
    person = list(map(json.loads, raw.splitlines()))
    rows = list(map(json.loads, lines))
    normal = b"".join(b for b, row in zip(lines, rows) if row["t"] != "projection")
    digest = hashlib.sha256(normal).hexdigest()
    if tag in ORIGINAL:
        require(digest == ORIGINAL[tag][extra], "changed original run")
    h, run = person[0], rows[0]
    require(f'{h["seed"]}-{h["periods"]}' == tag and bool(h.get("axes_probes")) == extra
            and run["person"]["sha256"] == hashlib.sha256(raw).hexdigest()
            and run["window"] == 1024 and run["top_k"] == 5
            and all(run["params"][k] == h[k] for k in run["params"]), "different history")
    compare(tag, person, rows, extra, totals, details, unique)
    return dict(baseline=digest, projected=hashlib.sha256(b"".join(lines)).hexdigest())


def table(root, tags, extra, details=None):
    totals = defaultdict(lambda: defaultdict(Counter))
    require(len(tags) == len(set(tags)), "duplicate history")
    unique = defaultdict(lambda: defaultdict(dict))
    hashes = {tag: replay(root, tag, extra, totals, unique, details) for tag in tags}
    if set(tags) == set(ORIGINAL) and not extra:
        old = totals["3m"]
        require([totals["3m/" + reason]["vault"]["asked"] for reason in
                 ("prompt", "neither", "paste", "faded", "rolled")] == [49, 13, 35, 68, 35],
                "original loss reasons changed")
        require(old["vault"]["asked"] == 200 and old["vault"]["hit"] == 0
                and old["window"]["hit"] == 0 and totals["all"]["vault"]["hit"] == 351
                and totals["all"]["window"]["hit"] == 618, "original cohort drift")
    for label, values in totals.items():
        for arm, score in values.items():
            if label in AGES:
                coverage = unique[label][arm]
                score["distinct_targets"] = len(coverage)
                score["distinct_hits"] = sum(coverage.values())
            require(score["hit"] + score["losses"] == values["window"]["hit"] + score["wins"],
                    "unpaired win")
            if label == "all" or label in AGES:
                for field, sample in (("hit", "asked"), ("false", "controls"),
                                      ("stale", "stale_of"), ("stale_only", "stale_of")):
                    s, n = score[field], score[sample]
                    score[field + "_bounds"] = [lower(s, n), 10000 - lower(n-s, n)] if n else None
                score["under_five"] = (20 * score["false"] < score["controls"]
                                       if score["controls"] else None)
    return {"sha256": hashes, "counts": totals,
            "unmeasured_ages": [label for label in AGES if label not in totals]}


def main(args):
    if args == ["--check"]:
        import unittest
        here = str(Path(__file__).resolve().parent)
        suite = unittest.defaultTestLoader.discover(here, pattern="test_longitudinal.py")
        require(suite.countTestCases(), "empty suite")
        return 0 if unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful() else 1
    if len(args) != 1:
        raise SystemExit("longitudinal.py --check | RUN_DIRECTORY")
    root = Path(args[0])
    report = {}
    with (root / "paired.jsonl").open("w", encoding="utf8", newline="\n") as details:
        for extra in (False, True):
            for name, tags in (("original", list(ORIGINAL)), ("fresh", FRESH),
                               *((tag, [tag]) for tag in FRESH)):
                report[name + ("/dated" if extra else "")] = table(
                    root, tags, extra, None if name in FRESH else details)
        report["tail"] = table(root, [TAIL], False, details)
    (root / "counts.json").write_text(json.dumps(report, sort_keys=True, indent=2) + "\n",
                                      encoding="utf8", newline="\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
