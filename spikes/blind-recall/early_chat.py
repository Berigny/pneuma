"""Fresh synthetic sessions. The router sees no answer keys or body text at read time."""

from collections import Counter
from contextlib import contextmanager, nullcontext
from functools import cache
from http.client import HTTPConnection
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from time import perf_counter

if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))

import chat_decision
import phrasing
import readings
import relations
import relevance
import routing

ARMS = ("prior", "complete", "early")
# A narrow subset of literal reports is eligible for preselection.
_SIMPLE = re.compile(r"My [a-z]+(?: [a-z]+){1,4}(?:(?: for| in) [A-Z][a-z]+)* is [A-Z][a-z]+\.")


def classify(text):
    """Return only a field for routing, or a field to protect on every read."""
    report = phrasing.read(text)
    if not report:
        return None, None
    field = report["field"]
    if (report["kind"] != "assert" or not _SIMPLE.fullmatch(text)
            or relevance._has_caution(text) or field.endswith((" key", " detail"))
            or not chat_decision._literal_label(field, report["value"])):
        return None, field
    return field, None


def requests(question):
    options = readings.propose(question)
    topics = [phrasing.ask(q) for q in options]
    if not topics or any(t is None for t in topics):
        return ()
    return tuple(dict.fromkeys(t[1] for t in topics))


def separate(field, other):
    # A binding can change the meaning of the question. A source can never
    # be excluded because a proposal has the same spelling or a high score.
    return bool(field in relations._FIELDS and other in relations._FIELDS
                and field != other and relations.separate(field, other))


def _tag(label):
    # Process-local equality hints. A collision can retain extra rows only.
    return hash(chat_decision._folded(label))


def shape(text, path):
    return bool(readings._NAMED.search(text)), tuple(path)


def moved(first, second):
    return first != second and any(i != j and x == y for i, x in enumerate(first) for j, y in enumerate(second))


class SessionIndex:
    """Disposable routing hints for a single trusted append-only fixture."""

    def __init__(self):
        self.view = routing.Directory([])
        self.protected = set()
        self.fields = {}
        self.literals = {}

    def record(self, pair, prompt):
        offered, protected = classify(prompt)
        self.view = self.view.append(*pair, offered)
        if protected:
            self.protected.add(protected)
        report = phrasing.read(prompt)
        if report:
            values = {_tag(v) for v in (report["value"], report["old"]) if v}
            self.literals.setdefault((report["field"], report["path"]), set()).update(values)
            if offered:
                self.fields[pair[0]] = (offered, shape(prompt, report["path"]), values)

    def read(self, question, receipts):
        wanted = requests(question)
        options = readings.propose(question)
        if not wanted:
            return self.view.select((), receipts, separate)
        shapes = {shape(q, phrasing.ask(q)[0]) for q in options}
        if len(shapes) != 1:
            return self.view.select((), receipts, separate)
        named, path = shapes.pop()
        target = set().union(*(self.literals.get((f, path), ()) for f in wanted))
        target.update(_tag(s) for label in (*path, *wanted)
                      for s in (label, *relevance._words(label)))
        retained, distinct = set(), set()
        for pid, (field, (role, other), values) in self.fields.items():
            if field in self.protected or target.intersection(values) or moved(path, other):
                retained.add(pid)
            elif named and role and len(path) == len(other) and path[-1] != other[-1]:
                distinct.add(pid)
            elif other and (role != named or other != path):
                retained.add(pid)
        eligible = set(self.view.select(wanted, receipts, separate))
        return tuple(pid for pid, _ in receipts
                     if pid in retained or (pid in eligible and pid not in distinct))


def exhaustive(question, turns):
    """Compute the complete control using source literals and paths, without routing tags."""
    wanted = requests(question)
    options = readings.propose(question)
    scopes = {(bool(readings._NAMED.search(q)), phrasing.ask(q)[0]) for q in options}
    if not wanted or len(scopes) != 1:
        return turns
    named, path = scopes.pop()
    check_pair = cache(separate)
    labels = [classify(row["text"]) for row in turns]
    reports = [phrasing.read(r["text"]) for r in turns]
    protected = {field for _, field in labels if field}
    target = {chat_decision._folded(value) for r in reports
              if r and r["field"] in wanted and r["path"] == path
              for value in (r["old"], r["value"]) if value}
    target.update(chat_decision._folded(s) for label in (*path, *wanted)
                  for s in (label, *relevance._words(label)))
    selected = []
    for row, (field, _), report in zip(turns, labels, reports, strict=True):
        if field and field not in protected:
            other = report["path"]
            role = bool(readings._NAMED.search(row["text"]))
            repeated = chat_decision._folded(report["value"]) in target
            if not repeated and not moved(path, other):
                if named and role and len(path) == len(other) and path[-1] != other[-1]:
                    continue
                if not other or (path == other and named == role):
                    if all(check_pair(w, field) for w in wanted):
                        continue
        selected.append(row)
    return selected


def objection(question, turns):
    for option in readings.propose(question):
        path, _ = phrasing.ask(option)
        for row in turns:
            report = phrasing.read(row["text"])
            if report and moved(path, report["path"]):
                return True
    return False


def check(question, rows, candidates):
    ids = {t["id"] for t in rows}
    return chat_decision.decide(question, rows, [i for i in candidates if i in ids],
                                indexed=False)["packet"]


def compare_case(request):
    """Original permission to cite is preserved for the earlier wording tests."""
    question, rows, ids = (request[k] for k in ("question", "turns", "candidates"))
    if not chat_decision.walk_trial._cut(rows, ids):
        return {name: None for name in ARMS}
    index = SessionIndex()
    receipts = []
    for i, row in enumerate(rows):
        pair = (row["id"], f"fixture-reply-{i}")
        receipts.append(pair)
        index.record(pair, row["text"])
    direct = exhaustive(question, rows)
    selected = index.read(question, receipts)
    if selected != tuple(r["id"] for r in direct):
        raise ValueError("different retained rows")
    early = [r for r in rows if r["id"] in selected]
    return dict(prior=check(question, rows, ids),
                complete=None if objection(question, rows) else check(question, direct, ids),
                early=None if objection(question, early) else check(question, early, ids))


def verified_rows(data, selected, available):
    if (data["opened"] != len(selected) or data["available"] != available
            or tuple(r["id"] for r in data["records"]) != tuple(selected)):
        raise ValueError("incomplete read")
    return [dict(id=r["id"], day=i + 1, status="live", text=r["text"])
            for i, r in enumerate(data["records"])]


def read_once(post, arm, question, receipts, index):
    start = perf_counter()
    selected = (index.read(question, receipts) if arm == "early"
                else tuple(p for p, _ in receipts))
    before = perf_counter()
    data = post("/trial/read", {"receipts": receipts, "selected": selected})
    after = perf_counter()
    rows = verified_rows(data, selected, len(receipts))
    retained = rows if arm == "early" else exhaustive(question, rows)
    packet = None if objection(question, rows) else check(question, retained, selected)
    stop = perf_counter()
    stats = dict(available=len(receipts), opened=data["opened"],
                 bytes=sum(len(r["text"].encode()) for r in rows),
                 context=len(packet[1].encode()) if packet else 0,
                 route=(before - start) * 1000, vault=(after - before) * 1000,
                 ms=(stop - start) * 1000)
    return packet, rows, tuple(r["id"] for r in retained), stats


@contextmanager
def vault(executable, *, scratch=None):
    """Isolated synthetic loopback transport, no user vault or service credentials."""
    allowed = {"PATH", "SYSTEMROOT", "WINDIR", "PATHEXT", "TEMP", "TMP", "TMPDIR",
               "HOME", "USERPROFILE", "LANG", "LC_ALL", "APPDATA", "LOCALAPPDATA"}
    env = {k: v for k, v in os.environ.items() if k.upper() in allowed}
    env["RAYON_NUM_THREADS"] = "2"
    with (tempfile.TemporaryDirectory(prefix="pneuma-early-") if scratch is None
          else nullcontext(scratch)) as tmp:
        root = Path(tmp)
        process = subprocess.Popen([executable, "--vault", root / "vault", "--keys", root / "keys"],
                                   env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                                   text=True, encoding="utf8")
        try:
            line = process.stderr.readline().strip()
            match = re.fullmatch(r"bridge listening at http://127[.]0[.]0[.]1:([0-9]+)", line)
            if not match:
                raise RuntimeError("trial bridge failed to start")
            connection = HTTPConnection("127.0.0.1", int(match[1]), timeout=60)

            def post(path, body):
                connection.request("POST", path, json.dumps(body).encode(),
                                   {"Content-Type": "application/json"})
                response = connection.getresponse()
                payload = response.read()
                if response.status != 200:
                    raise RuntimeError(f"trial failed on {path} with status {response.status}")
                return json.loads(payload)

            try:
                yield post
            finally:
                connection.close()
        finally:
            process.terminate()
            process.wait(timeout=15)
            process.stderr.close()


def session(post, prompts):
    """Alternate the order of the two reads. Never issue a read after capture of the question."""
    index = SessionIndex()
    receipts = []
    results = {}
    index_ms = 0
    for i, prompt in enumerate(prompts):
        if prompt.endswith("?"):
            order = ("early", "complete") if len(results) % 2 else ("complete", "early")
            outputs = {name: read_once(post, name, prompt, receipts, index) for name in order}
            full, early = outputs["complete"], outputs["early"]
            if full[0] != early[0] or full[2] != early[2]:
                raise ValueError(f"decision or eligibility changed at prompt {i}")
            positions = {p: j for j, (p, _) in enumerate(receipts)}
            for _, rows, _, _ in outputs.values():
                if any(row["text"] != prompts[positions[row["id"]]] for row in rows):
                    raise ValueError("vault source text mismatch")
            prior = check(prompt, full[1], list(positions))
            packets = dict(early=early[0], complete=full[0], prior=prior)
            answers = {name: (positions[p[0]], p[1]) if p else None for name, p in packets.items()}
            results[i] = (answers, {name: output[3] for name, output in outputs.items()})
        # Fixed acknowledgements are never read as evidence. Provider calls
        # run separately after all packets have been produced.
        data = post("/record-turn", dict(session_id="fixture", turn_id=f"pair-{i}",
                                        model="offline", prompt=prompt, reply="Recorded."))
        if data["written"] != "new":
            raise ValueError("lost capture")
        pair = data["prompt_id"], data["reply_id"]
        receipts.append(pair)
        start = perf_counter()
        index.record(pair, prompt)
        index_ms += (perf_counter() - start) * 1000
    post("/end-session", dict(session_id="fixture"))
    return results, index_ms


def outcome(packet, key):
    if packet is None:
        return "silent" if key["answer"] is None else "miss"
    return "supported" if packet == (key["citation"], key["answer"]) else "unsupported"


def summarize(examples):
    totals = {}
    for arm in ARMS:
        counts, groups, changes = Counter(), {}, Counter()
        challenged = exposed = 0
        for packets, key in examples:
            value = outcome(packets[arm], key)
            counts[value] += 1
            challenged += bool(key.get("forbidden"))
            if packets[arm]:
                exposed += any(v.casefold() == packets[arm][1].casefold()
                               for v in key.get("forbidden", ()))
            groups.setdefault(key["group"], Counter())[value] += 1
            changes[outcome(packets["prior"], key) + "->" + value] += 1
        totals[arm] = dict(counts=counts, groups=groups, paired=changes,
                           challenged=challenged, exposed=exposed)
    return totals


def percentile(values, q):
    return round(sorted(values)[math.ceil(len(values) * q) - 1], 3)


def run(executable, histories):
    measurements = {"complete": [], "early": []}
    index_ms = 0
    examples = []
    cases = []
    for prompts, keys in histories:
        with vault(executable) as post:
            results, build = session(post, prompts)
        if set(results) != set(keys):
            raise ValueError("missing probe")
        index_ms += build
        for i, (packets, times) in results.items():
            examples.append((packets, keys[i]))
            for name, row in times.items():
                measurements[name].append(row)
            cases.append((prompts[i], tuple(prompts[max(0, i-6):i]), packets["early"]))
    summary = summarize(examples)
    for name, rows in measurements.items():
        stats = {f: sum(row[f] for row in rows) for f in ("opened", "available", "bytes", "context")}
        stats["timing"] = {f: [percentile([row[f] for row in rows], q) for q in (.5, .95)]
                           for f in ("ms", "vault", "route")}
        stats["appendMs"] = round(index_ms if name == "early" else 0, 3)
        stats["totalMs"] = round(sum(row["ms"] for row in rows) + stats["appendMs"], 3)
        summary[name].update(stats)
    return summary, cases


def calibration():
    """Deliberately favourable distribution, reported apart from the independent trial."""
    prompts = ["My badge colour for Moss in East is Azure."]
    keys = {}
    for i in range(120):
        prompts.append(("My tag holder is Small.", "My cap colour is Grey.",
                        "My badge colour for Reed in West is Gold.")[i % 3])
        if i in (39, 119):
            keys[len(prompts)] = dict(group="direct", answer="Azure", citation=0, forbidden=[])
            prompts.append("What is my badge colour for Moss in East?")
    prompts.append("My badge appearance in East in Campus is not Azure.")
    keys[len(prompts)] = dict(group="objection", answer=None, citation=None, forbidden=["Azure"])
    prompts.append("What is my badge colour for Moss in East?")
    return [(prompts, keys)]


def panels():
    import long_panel
    import wording_panel
    earlier = [(compare_case(r), k) for r, k in wording_panel.cases()]
    extended = [(compare_case(r), k) for inputs in long_panel.histories()
                for r, k in chat_decision.review_history(*inputs)]
    return {"earlier": summarize(earlier), "extended": summarize(extended)}


if __name__ == "__main__":
    if len(sys.argv) == 1:
        print(json.dumps(panels(), sort_keys=True))
    elif len(sys.argv) == 3:
        import fresh_panel
        summary, cases = run(sys.argv[1], fresh_panel.histories())
        Path(sys.argv[2]).write_text(json.dumps(cases), encoding="utf8")
        print(json.dumps(dict(fresh=summary), sort_keys=True), flush=True)
        controlled, _ = run(sys.argv[1], calibration())
        print(json.dumps(dict(controlled=controlled), sort_keys=True))
    else:
        raise SystemExit("Supply the trial executable and a path for synthetic provider inputs.")
