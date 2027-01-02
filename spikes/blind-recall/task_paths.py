"""Experimental scope and evidence separation on closed synthetic catalogues.

No text gives a caller authority. The aliases propose a task or subject from
a local fixture. The registry provides the links. Each use is checked again.
"""
from collections import defaultdict
from dataclasses import dataclass
import re

from recursive_reader import STATES, level, lens_rules, registry, words
import role_reader
import property_requests
import part_requests


@dataclass(frozen=True)
class Result:
    selected: tuple = ()
    reason: str = "unresolved"
    tasks: tuple = ()
    alternatives: tuple = ()
    requests: tuple = ()
    traces: tuple = ()
    open_fields: tuple = ()


@dataclass(frozen=True)
class Slot:
    live: int | None = None
    doubt: bool = False

    def add(self, position, state):
        if state == "superseded":
            return self
        if state == "live":
            return Slot(position, self.doubt or self.live is not None)
        return Slot(self.live, True)


def aliases(names):
    return tuple(frozenset(words(n)) for n in names)


def task_request(text, tasks):
    """Find whole registered phrases, including competing inactive tasks."""
    spans = []
    for key, task in tasks.items():
        for name in task["names"]:
            pattern = r"(?<!\w)" + r"[\s-]+".join(map(re.escape, re.split(r"[\s-]+", name))) + r"(?!\w)"
            spans.extend((m.start(), m.end(), key) for m in re.finditer(pattern, text, re.I))
    keep = [(i, j, k) for i, j, k in spans if not any(
        a <= i and j <= b and (i, j) != (a, b) for a, b, _ in spans)]
    # Activity names can contain object or property words. Never score those twice.
    body = list(text)
    for i, j, _ in keep:
        body[i:j] = " " * (j-i)
    return tuple(sorted({k for _, _, k in keep})), "".join(body)


def properties(body):
    """Independent word alternatives for retrieval, never for evidence."""
    for pattern, extra in (
        (r"\b(?:gap|space|room)\b", "clearance"),
        (r"\b(?:across|through) (?:the )?(?:centre|center|middle)\b", "diameter"),
        (r"\b(?:far apart|separation)\b", "spacing"),
        (r"\bhow far\b", "distance"),
        (r"\bhow often\b", "interval"),
        (r"\bhow (?:steep|steeply)\b", "angle"),
        (r"\b(?:tilt|inclination)\b", "angle"),
        (r"\b(?:points?|faces?|facing)\b", "direction"),
        (r"\b(?:built|made|fabricated) (?:out )?(?:of|from)\b", "material"),
        (r"\b(?:how many|number of)\b", "count"),
        (r"\b(?:written|marked|printed) (?:on|there)\b", "label"),
    ):
        body = re.sub(pattern, lambda m: m.group() + " " + extra, body, flags=re.I)
    return body


class Snapshot:
    """Build one summary per property. No reuse across changing cuts."""

    def __init__(self, subjects, tasks, claims):
        self.labels, self.chains = registry(subjects)
        self.tasks = {}
        for task in tasks:
            key = task["id"]
            if (not key or key in self.tasks or key in self.chains or
                    task["root"] not in self.chains or task["state"] not in STATES or
                    not task["names"] or not all(aliases(task["names"]))):
                raise ValueError("invalid task")
            self.tasks[key] = dict(task, names=tuple(task["names"]))
        self.slots = {}
        self.artifacts = {}
        self.fields = defaultdict(set)
        for i, row in enumerate(claims):
            subject, field = row["subject"], row["attribute"]
            tokens = frozenset(words(field))
            if not tokens or subject not in self.labels or row["state"] not in STATES:
                raise ValueError("invalid claim")
            self.fields[subject, tokens].add(field)
            k = (subject, field)
            slot = self.slots.get(k, Slot())
            if row["state"] == "live" and slot.live is None:
                self.artifacts[k] = row.get("source")
            self.slots[k] = slot.add(i, row["state"])

    def read(self, text, mode="walk", *, blocked=(), detached=()):
        """A detached triple removes a checked subject/field/artifact link."""
        return self._read(text, mode, blocked=blocked, detached=detached)

    def _read(self, text, mode, *, blocked, detached, propose=None, task=None):
        if mode not in {"scoped", "plain", "walk", "anchored", "guarded", "parts", "compatible", "separate", "paired"}:
            raise ValueError("unknown control")
        tasks, body = task_request(text, self.tasks)
        if task is not None:
            if task not in self.tasks or (tasks and task not in tasks):
                return Result(reason="outside-task")
            if len(tasks) > 1:
                # Consume only the connector between the named tasks.
                body = re.sub(r"^([ ,:]*)(?:for\s+)?or(?=\s*[,.:])", "", body, flags=re.I)
            tasks = (task,)
        traces = []
        alternatives = ()
        requested = ()
        possible = ()

        def result(reason, selected=()):
            # Preserve unresolved references for inspection only. They
            # must never be returned as selected evidence.
            unresolved = () if selected else (tuple(requested) or possible)
            return Result(tuple(sorted(selected)), reason, tasks, alternatives,
                          tuple(requested), tuple(traces), unresolved)

        def verify(kind, path, *, source=True, relation=True, doubt=False):
            if mode == "plain":
                return (source and relation and not doubt and
                        not any(k in blocked for k in path))
            levels = [level(k, doubt=k in blocked) for k in path]
            last = levels[-1]
            last["source"] = source
            last["relation"] = relation
            last["doubt"] |= doubt
            decision = lens_rules.evaluate(levels)
            traces.append((kind, path, decision))
            return decision["allowed"]

        if len(tasks) != 1:
            if mode in {"walk", "anchored", "guarded", "parts", "compatible", "separate", "paired"}:
                for t in tasks:
                    verify("task-alternative", (t,), doubt=True)
            return result("task-ambiguous" if tasks else "task-missing")
        task = self.tasks[tasks[0]]
        root = task["root"]
        if mode != "scoped":
            if not verify("task", tasks, doubt=task["state"] != "live"):
                return result("task-held")
            if not verify("scope", self.chains[root],
                          relation=(tasks[0], "root", root) not in detached):
                return result("scope-held")

        # Scope is a positive relationship. Missing or disputed properties
        # never eliminate a rival. A stronger name outside scope stays visible.
        scoped = {k for k, path in self.chains.items() if root in path}
        labels = {k: self.labels[k] for k in scoped}
        paths = {k: self.chains[k][self.chains[k].index(root):] for k in scoped}
        request = re.split(r"[.!?;]", body.rstrip(" ?!"))[-1].strip()
        terms = set(words(request))
        mentions = {k: {name for name in names if name <= terms}
                    for k, names in self.labels.items()}
        alternatives = tuple(sorted(k for k in mentions if mentions[k]))
        inside = set().union(*(mentions[k] for k in scoped))
        # Record explicit scope failures and objections separately. A
        # refusal on a branch does not turn its sibling into a match.
        for k in alternatives:
            if mode in {"walk", "anchored", "guarded", "parts", "compatible", "separate", "paired"}:
                verify("alternative", self.chains[k], relation=k in scoped)
            if k not in scoped and k not in self.chains[root]:
                if any(not any(name <= other for other in inside) for name in mentions[k]):
                    return result("outside-scope")

        fields = {key for key in self.fields if key[0] in scoped}
        expanded = properties(body)
        # Auxiliary property words may not introduce a subject name.
        extra = set(words(expanded)) - set(words(body))
        if any(extra & name for names in labels.values() for name in names):
            expanded = body
        if propose is not None:
            proposals, reason = propose(body, labels, paths, fields)
        elif mode in {"parts", "compatible", "separate", "paired"}:
            proposals, reason = part_requests.bind(
                body, labels, paths, fields, strict=mode != "parts",
                separate=mode in {"separate", "paired"}, paired=mode == "paired")
        elif mode == "guarded":
            proposals, reason = property_requests.guarded(
                expanded, labels, paths, fields, original=body)
        else:
            bind = property_requests.bind if mode == "anchored" else role_reader.bind
            proposals, reason = bind(expanded, labels, paths, fields)
        if not proposals:
            # This is a conservative list of candidate fields on named
            # subjects, including fields without a live source. It cannot
            # feed back into identity selection or grant a disclosure.
            cues = set(words(expanded))
            possible = tuple(sorted(
                (key, field) for key, tokens in fields if key in alternatives
                and role_reader.strength(cues, tokens)
                for field in self.fields[key, tokens]))
            return result(reason)
        if any(len(self.fields[k]) != 1 for k in proposals):
            return result("field-collision")
        requested = tuple((k, next(iter(self.fields[k, field]))) for k, field in proposals)
        answer = []
        held = []
        for key in requested:
            subject, field = key
            slot = self.slots[key]
            artifact = self.artifacts.get(key)
            if mode == "scoped":
                if slot.live is not None and not slot.doubt:
                    answer.append(slot.live)
                continue
            # Test both paths separately. A citation is allowed outside
            # the activity only via this particular checked relation.
            subject_ok = verify("subject", self.chains[subject],
                                relation=root in self.chains[subject])
            claim_ok = verify("property", (subject,), source=slot.live is not None,
                              doubt=slot.doubt)
            linked = (subject, field, artifact) not in detached
            artifact_ok = artifact in self.chains and verify(
                "artifact", self.chains[artifact], relation=linked)
            if subject_ok and claim_ok and artifact_ok:
                answer.append(slot.live)
            else:
                held.append("subject-held" if not subject_ok else
                            "property-held" if not claim_ok else "artifact-held")
        if len(answer) != len(requested):
            return result(held[0] if held else "incomplete")
        return result("selected", answer)
