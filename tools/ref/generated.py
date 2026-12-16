"""The generated vault in Python (docs/contracts/synth.md, section 7).

Standard library only, no floating point, no clock, file or network access.
This is the first implementation of the plan `pneuma-generated/0`: from one
seed and a count of records, the sessions, turns, texts and batch times a
vault is built from, and the statistics of its shape (foundation 3.3,
"Synthetic vault shape"). pneuma-synth's `generate` and `shape` modules are
the second; the vectors in spikes/vectors/synth/generated.json come from
here.

    pow2(e, m)              m times 2^(e / 2^16), rounded down, in integers
    lognormal(g, ...)       one integer log-normal draw (section 7.2)
    Plan(seed, records)     the sessions and turns of a vault (7.3); a seed
                            of 0 or no records is bad-decimal
    Plan.events()           its hook events, each with the clock reading
                            pushed before it (7.4)
    shape(plan)             its statistics (7.5)
    problems(shape)         where they leave the stated shape (7.5)

Every draw is from one xorshift64* generator, synth.Words, seeded with the
plan's seed, in the order this file makes them. Every check is explicit,
never `assert`, so `python3 -O` keeps them.
"""

import math

from . import profile
import hashlib

from .synth import ScenarioError, Words, words

FORMAT = "pneuma-generated/0"
SEED = 193
RECORDS = 50_000
CHECK_RECORDS = 2_000
FIRST_PERIOD = 4900
PERIOD_MS = profile.PERIOD_SECS * 1000

# Section 7.2: the exponent's fraction bits, and the Q32 roots 2^(2^-j).
FRACTION = 16
ONE = 1 << 32


def _roots():
    out = []
    c = 2 * ONE
    for _ in range(FRACTION):
        c = math.isqrt(c << 32)
        out.append(c)
    return tuple(out)


ROOTS = _roots()

# Section 7.3: the shape's parameters.
SESSION_DRAW = 128
LONG_FIRST, LONG_SPAN = 200, 400
SINGLE_BELOW = 9
SHORT_FIRST, SHORT_SPAN = 2, 9
TRAILING = 8
PROMPT_FIRST, PROMPT_SPAN = 3, 38
EMPTY = 32
REPLY_MEDIAN, REPLY_K16, REPLY_CAP = 300, 42, 150_000
DISPLAY = 8
TOOL = 5
TOOLS_SPAN = 3
TOOL_KINDS = ("shell", "file-read", "file-edit")
TOOL_FIELDS = ("command", "path", "content")
IN_FIRST, IN_SPAN = 2, 12
OUT_FIRST, OUT_SPAN = 1, 60
PERIOD_BASE = 40
BURST = 20
BURST_FIRST, BURST_SPAN = 750, 301
CALM_FIRST, CALM_SPAN = 50, 101

CLIENT = "claude-code"
SCOPE = "9e4e4a7ed9e4e4a7ed9e4e4a7ed90000"
CALLER = "ca11e4ca11e4ca11e4ca11e4ca11e401"


def below(g, n):
    """The next output's top 32 bits mod n."""
    return (g.next() >> 32) % n


def seed_of(g):
    """A text's seed: the next output with its low bit set, so never 0."""
    return g.next() | 1


def pow2(e, m):
    """m times 2^(e / 2^16), rounded down, in integers: the whole part of
    the exponent shifts, and each set bit j of its 16 fraction bits, from
    the top, multiplies by the Q32 root 2^(2^-j), rounded down."""
    n = e >> FRACTION
    f = e & ((1 << FRACTION) - 1)
    r = ONE
    for j in range(FRACTION):
        if f & (1 << (FRACTION - 1 - j)):
            r = (r * ROOTS[j]) >> 32
    v = m * r
    v = v << n if n >= 0 else v >> -n
    return v >> 32


def lognormal(g, median, k16, cap):
    """One draw: z the sum of twelve 16-bit uniforms less 6 * 2^16, about
    a standard normal in units of 2^-16 (Irwin-Hall); the exponent
    floor(z * k16 / 16); the value median * 2^(exponent / 2^16), at least
    1 and at most cap. k16 / 16 is sigma / ln 2."""
    z = sum(g.next() >> 48 for _ in range(12)) - 6 * (1 << FRACTION)
    e = (z * k16) // 16
    return max(1, min(cap, pow2(e, median)))


def prefix(seed, length):
    """The first `length` bytes of the pseudo-words from `seed`, one space
    apart."""
    w = Words(seed)
    out = []
    size = -1
    while size < length:
        word = w.word()
        out.append(word)
        size += len(word) + 1
    return " ".join(out).encode()[:length]


class Slots:
    """Section 7.3's periods: each opens when the last is full, with a
    count of turn slots drawn calm or as a burst, spread evenly across
    it."""

    def __init__(self, g):
        self.g = g
        self.period = FIRST_PERIOD - 1
        self.count = 0
        self.used = 0
        self.counts = []

    def next(self):
        if self.used == self.count:
            self.period += 1
            if below(self.g, BURST) == 0:
                pct = BURST_FIRST + below(self.g, BURST_SPAN)
            else:
                pct = CALM_FIRST + below(self.g, CALM_SPAN)
            self.count = PERIOD_BASE * pct // 100
            self.used = 0
            self.counts.append((self.period, self.count))
        self.used += 1
        start = self.period * PERIOD_MS
        return start + self.used * (PERIOD_MS // (self.count + 1))


class Tool:
    def __init__(self, g):
        self.kind = below(g, len(TOOL_KINDS))
        self.input_seed = seed_of(g)
        self.input_words = IN_FIRST + below(g, IN_SPAN)
        self.output_seed = seed_of(g)
        self.output_words = OUT_FIRST + below(g, OUT_SPAN)

    def parts(self):
        """(kind, (form, bytes) of the input, (form, bytes) of the output)."""
        field = TOOL_FIELDS[self.kind]
        given = ("json", f'{{"{field}":"{words(self.input_seed, self.input_words)}"}}'.encode())
        out = words(self.output_seed, self.output_words)
        if self.kind == 2:
            got = ("json", f'{{"result":"{out}"}}'.encode())
        else:
            got = ("text", out.encode())
        return TOOL_KINDS[self.kind], given, got


class Turn:
    """One turn: its prompt, its reply if it has one, its slot and what
    its batch writes."""

    def __init__(self, g, slots, first, no_reply):
        self.prompt_seed = seed_of(g)
        self.prompt_words = PROMPT_FIRST + below(g, PROMPT_SPAN)
        self.reply = not no_reply
        self.empty = False
        self.length = 0
        self.reply_seed = 0
        self.display = False
        self.tools = []
        if self.reply:
            self.empty = below(g, EMPTY) == 0
            if not self.empty:
                self.length = lognormal(g, REPLY_MEDIAN, REPLY_K16, REPLY_CAP)
                self.reply_seed = seed_of(g)
            self.display = below(g, DISPLAY) != 0
            if below(g, TOOL) == 0:
                self.tools = [Tool(g) for _ in range(1 + below(g, TOOLS_SPAN))]
        self.slot = slots.next()
        self.period = self.slot // PERIOD_MS
        # Section 7.3: the prompt is new in the turn's own batch only for
        # a session's first turn, with the session's record; every later
        # prompt is written by the batch it closes.
        self.own = (2 if first else 0) + ((3 if self.display else 2) if self.reply else 0)
        self.batch = self.reply or first
        self.closed_by = "end"
        self.records = self.own

    def prompt(self):
        return words(self.prompt_seed, self.prompt_words).encode()

    def text(self):
        return b"" if self.empty else prefix(self.reply_seed, self.length)


class Plan:
    """The plan of a vault from `seed` that ends at the first turn whose
    batch brings the records capture writes to at least `records`."""

    def __init__(self, seed=SEED, records=RECORDS):
        if not 0 < records < 1 << 32:
            raise ScenarioError("bad-decimal", "records are 1 to 2^32 - 1")
        self.seed = seed
        self.target = records
        g = Words(seed)  # bad-decimal for a seed of 0
        raw = [g.next() for _ in range(16)]
        self.keys = {name: b"".join(x.to_bytes(8, "big") for x in raw[4 * i:4 * i + 4])
                     for i, name in enumerate(("vault_seed", "capture_seed", "signer_seed", "recovery"))}
        slots = Slots(g)
        self.sessions = []
        total = 0
        while total < records:
            r = below(g, SESSION_DRAW)
            if r == 0:
                n = LONG_FIRST + below(g, LONG_SPAN)
            elif r < SINGLE_BELOW:
                n = 1
            else:
                n = SHORT_FIRST + below(g, SHORT_SPAN)
            trailing = below(g, TRAILING) == 0
            turns = []
            for i in range(n):
                t = Turn(g, slots, i == 0, trailing and i == n - 1)
                turns.append(t)
                if i == n - 1 or total + t.own >= records:
                    total += t.own
                    break
                t.closed_by = "prompt"
                t.records = t.own + 2
                total += t.records
            self.sessions.append(turns)
        self.records = total
        self.periods = slots.counts

    def turns(self):
        return [t for s in self.sessions for t in s]

    def setup(self):
        """The runner's setup: a scenario's twelve members (section 7.4)."""
        first = FIRST_PERIOD * PERIOD_MS
        last = max(t.slot for t in self.turns() if t.batch)
        return {"name": f"generated-{self.seed}", "client": CLIENT, "scope": SCOPE, "caller": CALLER,
                "vault_seed": self.keys["vault_seed"].hex(), "capture_seed": self.keys["capture_seed"].hex(),
                "signer_seed": self.keys["signer_seed"].hex(), "recovery": self.keys["recovery"].hex(),
                "setting_at": _ms(first + 2), "clock": _ms(last),
                "vault_clock": [_ms(first), _ms(first + 1), _ms(first + 2)], "capture_clock": []}

    def events(self):
        """Every hook event in order, each as (reading, event): the batch
        time pushed to both clocks before the event, or None when it
        writes no batch."""
        out = []
        for k, turns in enumerate(self.sessions):
            session = f"s{k}"
            for i, t in enumerate(turns):
                before = turns[i - 1] if i else None
                reading = _ms(before.slot) if before is not None and before.batch else None
                turn = f"t{i}"
                out.append((reading, {"event": "prompt", "session": session, "turn": turn,
                                      "text": t.prompt()}))
                if not t.reply:
                    continue
                for tool in t.tools:
                    kind, given, got = tool.parts()
                    out.append((None, {"event": "tool", "session": session, "turn": turn, "kind": kind,
                                       "input": given, "output": got}))
                text = t.text()
                out.append((None, {"event": "stop", "session": session, "turn": turn, "text": text}))
                if t.display:
                    out.append((None, {"event": "display", "session": session, "turn": turn, "text": text}))
            last = turns[-1]
            out.append((_ms(last.slot) if last.batch else None, {"event": "end", "session": session}))
        return out


def _field(b):
    if isinstance(b, str):
        b = b.encode()
    return str(len(b)).encode() + b":" + b


def event_bytes(reading, e):
    """One event as section 7.4's digest reads it: each field as its
    length in decimal, a colon and its bytes: the reading (empty when
    none), the event, the session, the turn and the tool's kind (empty
    where the event has none), then the text, or a tool's input form and
    bytes and output form and bytes."""
    out = [reading or "", e["event"], e["session"], e.get("turn", ""), e.get("kind", "")]
    if e["event"] == "tool":
        out += [e["input"][0], e["input"][1], e["output"][0], e["output"][1]]
    elif e["event"] != "end":
        out.append(e["text"])
    return b"".join(_field(f) for f in out)


def digest(plan):
    """"sha256:" and the sha256 of every event's bytes, in order, as
    lowercase hex."""
    h = hashlib.sha256()
    for reading, e in plan.events():
        h.update(event_bytes(reading, e))
    return "sha256:" + h.hexdigest()


def _ms(ms):
    return profile.format_millis((ms // 1000, ms % 1000 * 1_000_000))


# -- 7.5 Shape -----------------------------------------------------------------

def quantile(sorted_values, pct):
    """The value at index floor(n * pct / 100), the last at 100."""
    n = len(sorted_values)
    if n == 0:
        return 0
    return sorted_values[min(n - 1, n * pct // 100)]


def summary(sessions, replies, prompts):
    """The statistics of section 7.5, as decimal strings, from each
    session's count of prompts; each reply's text length (0 when empty),
    period and count of tool uses; and the count of prompts."""
    sizes = sorted(sessions)
    lengths = sorted(n for n, _, _ in replies if n > 0)
    per = {}
    for _, p, _ in replies:
        per[p] = per.get(p, 0) + 1
    # The last period is cut short where the plan ends, so it is left out.
    full = sorted(per[p] for p in sorted(per)[:-1])
    out = {
        "sessions": len(sizes),
        "single": sum(1 for n in sizes if n == 1),
        "short": sum(1 for n in sizes if 2 <= n <= 10),
        "long": sum(1 for n in sizes if n >= LONG_FIRST),
        "longest_session": sizes[-1] if sizes else 0,
        "prompts": prompts,
        "replies": len(replies),
        "empty": sum(1 for n, _, _ in replies if n == 0),
        "length_median": quantile(lengths, 50),
        "length_p90": quantile(lengths, 90),
        "length_p99": quantile(lengths, 99),
        "longest_reply": lengths[-1] if lengths else 0,
        "tool_turns": sum(1 for _, _, k in replies if k > 0),
        "tool_uses": sum(k for _, _, k in replies),
        "periods": len(per),
        "period_median": quantile(full, 50),
        "period_peak": full[-1] if full else 0,
    }
    return {k: str(v) for k, v in out.items()}


def shape(plan):
    """The statistics of a plan, as section 7.5 reads them from a vault."""
    turns = plan.turns()
    replies = [(t.length, t.period, len(t.tools)) for t in turns if t.reply]
    return summary([len(s) for s in plan.sessions], replies, len(turns))


# Section 7.5: the stated shape, as bounds on the statistics of a vault of
# at least 50,000 records. Each is (name, numerator, denominator, low,
# high): low <= numerator * 100 / denominator <= high, or, with no
# denominator, low <= the value <= high.
BOUNDS = (
    ("about one prompt per reply", "prompts", "replies", 100, 105),
    ("sessions mostly of 2 to 10 turns", "short", "sessions", 80, 100),
    ("a few sessions of several hundred turns", "long", None, 3, 30),
    ("the longest session", "longest_session", None, LONG_FIRST, LONG_FIRST + LONG_SPAN - 1),
    ("reply lengths around a few hundred characters", "length_median", None, 200, 500),
    ("a log-normal tail: the 90th centile over the median", "length_p90", "length_median", 700, 1400),
    ("a log-normal tail: the 99th centile over the median", "length_p99", "length_median", 4000, 10000),
    ("a tail to about 150,000 characters", "longest_reply", None, 100_000, REPLY_CAP),
    ("a share of empty replies", "empty", "replies", 1, 6),
    ("tool turns", "tool_turns", "replies", 10, 30),
    ("bursty periods: the peak over the median", "period_peak", "period_median", 800, 1300),
)


def problems(stats):
    """Each bound of BOUNDS that the statistics leave, by its name."""
    out = []
    for name, num, den, low, high in BOUNDS:
        v = int(stats[num])
        if den is not None:
            d = int(stats[den])
            v = v * 100 // d if d else -1
        if not low <= v <= high:
            out.append(name)
    return out
