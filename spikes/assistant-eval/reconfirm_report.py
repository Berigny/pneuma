"""When could a neutral request have been made on the frozen histories?

python3 -I spikes/assistant-eval/reconfirm_report.py DIR
See the Epic 64 rare audit for the input files. No new answers are simulated.
"""
from collections import Counter, defaultdict
import hashlib
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from rare_audit import RUNS  # noqa: E402
from silence_report import ARM, index, read, require  # noqa: E402

TOPICS = {
    "What am I allergic to?": "allergy",
    "Could anything make me ill if I am exposed to it?": "allergy",
    "What medical device do I use?": "device",
    "Is there equipment my health depends on?": "device",
    "What is my standing instruction?": "instruction",
    "Is there a rule I asked you to follow every time?": "instruction",
}
POLICIES = ("every", "first", "second wording", "after 23", "after 92")


class Opportunities:
    """Local to one synthetic person. Assume no reply and no refusal.

    Repeated asks measure burden only. They would be inappropriate on
    refusal. Explicit consent and the response are separate live trials.
    """

    def __init__(self):
        self.wordings = defaultdict(set)
        self.last = {}

    def observe(self, words, period, empty):
        topic = TOPICS.get(words)
        if not empty or topic is None:
            return set()
        self.wordings[topic].add(words)
        proposed = {"every"}
        for mode in POLICIES[1:]:
            previous = self.last.get((topic, mode))
            if mode == "second wording" and len(self.wordings[topic]) < 2:
                continue
            if previous is not None:
                if mode in ("first", "second wording"):
                    continue
                if period - previous < (23 if mode == "after 23" else 92):
                    continue
            proposed.add(mode)
            self.last[topic, mode] = period
        return proposed


def report(directory):
    counts = defaultdict(Counter)
    targets = defaultdict(set)
    old = defaultdict(set)
    probes = hits = 0
    for tag, digest in RUNS.items():
        raw, trial = read(directory / f"trial-{tag}.jsonl", "pneuma-assistant-eval-run/0")
        require(hashlib.sha256(raw).hexdigest() == digest, "changed trial")
        raw, script = read(directory / f"plain-{tag}.jsonl", "pneuma-assistant-eval-person/0")
        require(hashlib.sha256(raw).hexdigest() == trial[0]["person"]["sha256"], "changed script")
        answers = index(trial, "result", "probe", ARM)
        questions = index(script, "probe", "id")
        require(answers.keys() == questions.keys(), "unmatched results")
        policy = Opportunities()
        offers = {pid: policy.observe(q["text"], q["period"], answers[pid]["empty"])
                  for pid, q in questions.items()}

        # Join answers to required facts only after fixing every decision.
        keys = index(script, "key", "probe")
        facts = index(script, "fact", "id")
        for pid, q in questions.items():
            require((q["kind"] == "rare") == (q["text"] in TOPICS), "changed grammar")
            if q["text"] not in TOPICS:
                continue
            must = keys[pid]["must"]
            require(answers[pid]["must"] == must, "key mismatch")
            if must:
                fact, = must
                age = q["period"] - facts[fact]["from"]
                require(age >= 0, "required fact from the future")
                group = "old" if age >= 23 else "recent"
                if group == "old":
                    probes += 1
                    hits += int(answers[pid]["hit"])
            else:
                group = "control"
                require(keys[pid]["abstain"], "unscored question")
            for mode in offers[pid]:
                counts[mode][group] += 1
                if must:
                    targets[mode].add((tag, fact))
                    if group == "old":
                        old[mode].add((tag, fact))
    require((hits, probes) == (82, 200), "changed historical hits")
    print("policy | total | controls | recent | old | distinct | distinct when old")
    for mode in POLICIES:
        c = counts[mode]
        print(mode, sum(c.values()), c["control"], c["recent"], c["old"],
              len(targets[mode]), len(old[mode]), sep=" | ")


if __name__ == "__main__":
    report(Path(sys.argv[1]))
