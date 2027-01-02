"""One-turn clarification over an immutable synthetic project cut.

Only the private proposal step sees registered phrases and parent links.
The shared reader rechecks the complete task, subject and citation paths.
"""
from dataclasses import dataclass
import re

from part_requests import bind, EXCLUDE, NEGATIVE, property_head
from recursive_reader import words
from request_units import compatible, DIMENSIONS, LINEAR
from task_paths import Snapshot, task_request


PROMPTS = {
    "task": "Which activity is this for?",
    "subject": "Which part do you mean? You can name its parent.",
    "property": "Which property or measurement do you mean?",
}
JOIN = r"\b(?:and|followed by|as well as)\b"
# Function words may surround a choice. Every remaining word must belong
# to the same registered option. No answer is appended to the old query.
FILLER = set(words("I mean meant please one on in at from for under part belonging to it its is that"))
FRAME = re.compile(
    r"^(?:(?:please\s+)?(?:use|choose|select)|"
    r"i(?:'m| am| was)?(?:\s+(?:looking at|referring to|asking for|after|need|want|mean|meant))?|"
    r"(?:it|that)(?:'s| is))\s+", re.I)
BROAD = re.compile(r"\b(?:size|dimensions?|how (?:big|large|small))\b", re.I)


def unbound_part(text, known):
    # A noun in a relational slot can designate an unregistered component.
    # Withhold the container even if it has the requested property.
    phrases = re.findall(
        r"\b(?:the|its|a|an)\s+([\w-]+)\s+(?:inside|within|beneath|attached to|"
        r"fitted to|mounted on|under|of|on|in)\s+(?:the|a|an|that|this)\b", text, re.I)
    return any(set(words(noun)) - known for noun in phrases)


@dataclass(frozen=True)
class Turn:
    selected: tuple = ()
    reason: str = "unresolved"
    question: str = ""


@dataclass(frozen=True)
class Choice:
    axis: str
    options: tuple

    def narrow(self, reply):
        if (len(reply) > 160 or re.search(EXCLUDE + "|" + JOIN, reply, re.I)
                or re.search(r"\b(?:never|no|neither|nor|don.t|isn.t|wasn.t)\b", reply, re.I)):
            return None
        core = FRAME.sub("", reply.strip().replace("’", "'"), count=1)
        terms = set(words(core)) - FILLER
        matches = [key for key, names in self.options
                   if terms and any(terms <= name for name in names)]
        return matches[0] if len(matches) == 1 else None


def witnesses(terms, labels):
    """A repeated name is one constraint with several possible witnesses."""
    hits = {}
    for key, names in labels.items():
        for name in names:
            if name <= terms:
                hits.setdefault(name, set()).add(key)
    # A qualified phrase owns its contained noun. Separate names still
    # require a connected chain, regardless of surface order or depth.
    return {name: hits[name] for name in hits if not any(name < n for n in hits)}


def endpoints(groups, paths):
    """Conjoin the name constraints while ascending each proposed branch."""
    def covers(chain, missing):
        if not missing:
            return True
        if not chain:
            return False
        return covers(chain[:-1], [g for g in missing if chain[-1] not in g])

    return {key for group in groups for key in group if covers(paths[key], groups)}


def subjects(terms, labels, paths, either):
    hits = witnesses(terms, labels)
    keys = endpoints(list(hits.values()), paths)
    if either and not keys:
        # Two explicit alternatives can be on different branches.
        named = set().union(*hits.values())
        keys = named - {k for child in named for k in paths[child][:-1]}
    if not keys and not hits:
        # A shared shortened name is a reason to ask, never to select.
        short = {k for k, names in labels.items() if any(n & terms for n in names)}
        if len(short) > 1:
            keys = short
    return keys, set().union(*hits), bool(hits)


def field_options(text, keys, names, fields, structural):
    """Match a whole property first. Preserve competing qualified forms."""
    terms = set(words(text)) - names
    required = terms & DIMENSIONS if "or" not in terms else set()
    hints = set() if structural else property_head(text, terms)
    options = {field for k, field in fields if k in keys
               and required <= field and compatible(text, field, motion=True)}
    whole = {field for field in options if field <= terms}
    if whole:
        return {field for field in whole if not any(field < other for other in whole)}
    if BROAD.search(text):
        sizes = {f for f in options if f & LINEAR}
        # A single registered measure cannot define an unknown request.
        return sizes if len(sizes) > 1 else set()
    if hints:
        return {field for field in options if field & hints}
    partial = {field for field in options if field & terms}
    return partial if len(partial) > 1 else set()


class Proposal:
    """Resolve relationships without inspecting availability or source state."""

    def __init__(self, resolution, structural):
        self.structural = structural
        self.resolution = resolution
        self.choice = None

    def pick(self, axis, options):
        choice = Choice(axis, tuple(sorted(options.items())))
        if self.resolution is None:
            self.choice = choice
        elif choice == self.resolution[0]:
            return self.resolution[1]
        return None

    def __call__(self, body, labels, paths, fields):
        fallback, reason = (), "missing-relationship"
        if not self.structural:
            fallback, reason = bind(body, labels, paths, fields,
                                    strict=True, separate=True, paired=True)
        if re.search(NEGATIVE, body, re.I):
            return (), "excluded"
        sentences = re.split(r"[.!?;]", body.rstrip(" ?!"))
        clauses = re.split(JOIN, sentences[-1], flags=re.I)
        if len(clauses) > 2 or not all(p.strip() for p in clauses):
            return (), "unresolved-clause"
        context = " ".join(sentences[:-1])
        previous = set(words(context))
        prior, _, _ = subjects(previous, labels, paths, "or" in previous)
        # A reference to an earlier alternative can leave the noun out.
        # Keep every branch until the reply identifies just one.
        prior_choice = "or" in previous and len(prior) > 1
        proposals = []
        for clause in clauses:
            terms = set(words(clause))
            either = "or" in terms
            keys, names, complete = subjects(terms, labels, paths, either)
            if not keys and not complete and (prior_choice or BROAD.search(clause)):
                keys = prior
            if len(prior) == 1 and terms & {"it", "its", "itself", "this", "that", "there"}:
                parent = next(iter(prior))
                if not keys and not complete:
                    keys = prior
                elif len(keys) > 1:
                    # A shortened possessive follows one edge. An explicit
                    # name can identify a more distant descendant.
                    if not complete and "its" in terms:
                        keys = {k for k in keys if paths[k][:-1] == paths[parent]}
                    elif not complete and "itself" in terms:
                        keys &= set(paths[parent])
                    else:
                        keys = {k for k in keys if parent in paths[k] or k in paths[parent]}
                    if not keys:
                        return (), "incompatible-parent"
            if not keys:
                if complete:
                    return (), "disconnected"
                break
            resolved = False
            if len(keys) > 1:
                options = {k: (frozenset().union(*(name for p in paths[k]
                                                   for name in labels[p])),) for k in keys}
                key = self.pick("subject", options)
                if key is None:
                    return (), "ambiguous-subject"
                keys = {key}
                resolved = True
            key = next(iter(keys))
            possible = field_options(clause, keys, names, fields, self.structural)
            if len(possible) > 1:
                field = self.pick("property", {f: (f,) for f in possible})
                if field is None:
                    return (), "ambiguous-property"
                resolved = True
            elif possible:
                field = next(iter(possible))
            else:
                break
            if either and not resolved:
                return (), "unresolved-choice"
            if field <= names and not any(words(clause).count(w) > 1 for w in field):
                return (), "property-in-name"
            if unbound_part(clause, names | field):
                return (), "unbound-part"
            # A fragment of a deeper registered name can indicate a
            # component. Its parent's answer cannot fill that gap.
            extra = terms - names - field
            if any(key in paths[k][:-1] and any(n & extra for n in labels[k])
                   for k in labels):
                return (), "possible-descendant"
            proposals.append((key, field))
            prior = keys
            prior_choice = False
        if len(proposals) == len(clauses) and len(set(proposals)) == len(clauses):
            if fallback and set(fallback) != set(proposals):
                return (), "competing-bindings"
            return proposals, "proposed"
        if self.resolution or "or" in words(body):
            return (), "incomplete"
        # Preserve existing handling of ellipsis and explicit shared units.
        return fallback, reason


class Conversation:
    """One private reader per synthetic conversation. Replacing it drops pending work."""

    def __init__(self, subjects, tasks, claims, *, blocked=(), detached=(), structural=False):
        self._structural = structural
        self._cut = Snapshot(subjects, tasks, claims)
        self._blocked = frozenset(blocked)
        self._detached = frozenset(detached)
        self._pending = None

    def ask(self, text):
        self._pending = None
        # Strip sentence terminators before detecting task spans, checking
        # scope and binding clauses. Keep internal boundaries unchanged.
        request = text.rstrip(" \r\n\t.!?;")
        return self._read(request) if request else Turn(reason="empty-request")

    def reply(self, text):
        pending, self._pending = self._pending, None
        if pending is None:
            return Turn(reason="no-question")
        original, choice = pending
        key = choice.narrow(text)
        if key is None:
            return Turn(reason="unresolved-reply")
        return self._read(original, (choice, key))

    def _read(self, text, resolution=None):
        tasks, _ = task_request(text, self._cut.tasks)
        chosen = None
        proposal = Proposal(resolution, self._structural)
        if len(tasks) != 1:
            options = {key: tuple(frozenset(words(n)) for n in t["names"])
                       for key, t in self._cut.tasks.items() if not tasks or key in tasks}
            chosen = proposal.pick("task", options)
        result = self._cut._read(text, "paired", blocked=self._blocked,
                                 detached=self._detached, propose=proposal, task=chosen)
        if proposal.choice is not None and not result.selected:
            self._pending = (text, proposal.choice)
            return Turn(reason=proposal.choice.axis, question=PROMPTS[proposal.choice.axis])
        return Turn(result.selected, result.reason)
