"""Check the runtime dependencies against the handoff between epics."""
from pathlib import Path
import re
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    import plan_walk
finally:
    sys.path.pop(0)


BASE = Path(__file__).resolve().parents[1] / "epics"


def held(n, *inputs):
    plan, = BASE.glob(f"epic-{n}-*/*.spl")
    facts, rules, prefers = plan_walk.read(plan)
    # Explicitly simulate missing evidence even when later records are pinned.
    facts = {x for x in facts if not x.startswith("completed-")
             and not x.endswith(("-approved", "-accepted"))} | set(inputs)
    text, clash = plan_walk.rule_set("review", facts, rules, prefers)
    compiled = plan_walk.reason.compile_set(plan_walk.reason.parse_toml(text))
    result = plan_walk.reason.run(compiled, [(f,) for f in sorted(facts - clash)])
    return {row[0] for row in result.held()} | facts


class Runtime(unittest.TestCase):
    def test_claims_follow_the_renumbered_contracts(self):
        for number in range(82, 86):
            epic, = BASE.glob(f"epic-{number}-*")
            contract = (epic / f"epic-{number}.contract.yaml").read_text("utf8")
            for ticket in (epic / "tickets").glob("E*.md"):
                with self.subTest(ticket=ticket):
                    contents = ticket.read_text("utf8")
                    ids = re.findall(r'^id = "(rule-\d+-\d+)"', contents, re.M)
                    self.assertTrue(ids)
                    for claim in ids:
                        self.assertIn(claim.upper() + ":", contract)
                        self.assertIn(claim.upper() + ".", contents)

    def test_recovery_requirements_match_the_ticket(self):
        epic, = BASE.glob("epic-83-*")
        ticket, = (epic / "tickets").glob("E83-T03-*.md")
        claim = re.search(r'^says = "(.+)"$', ticket.read_text("utf8"), re.M)[1]
        contract = (epic / "epic-83.contract.yaml").read_text("utf8")
        plan, = epic.glob("*.spl")
        self.assertIn(f'RULE-83-03: "{claim}"', contract)
        self.assertIn(f'(acceptance "{claim}")', plan.read_text("utf8"))
        for requirement in ("matching ciphertext", "key generations", "independent current witness",
                            "suppression records", "semantic versions", "same-length forks"):
            self.assertIn(requirement, claim)

    def test_roadmap_dependencies_need_each_reviewed_handoff(self):
        for epic, task, required in (
            (86, "sealed-payloads", ["identity-records-handoff-approved"]),
            (86, "recovery-bundle", ["completed-identity-state-machine", "sealed-exchange-handoff-approved"]),
            (86, "projection-rehydration", ["completed-recovery-bundle", "rehydration-handoff-approved"]),
            (88, "worker-registry", ["completed-canonical-packet", "provider-registry-handoff-approved"]),
            (89, "individuation-continuity", ["epic-86-handoff-accepted", "epic-88-handoff-accepted",
                                               "model-swap-handoff-approved"]),
            (89, "maturation-fork", ["completed-individuation-continuity", "identity-restore-handoff-approved"]),
        ):
            ready = "ready-" + task
            with self.subTest(task=task):
                self.assertIn(ready, held(epic, *required))
                for missing in required:
                    self.assertNotIn(ready, held(epic, *(f for f in required if f != missing)))

    def test_independent_reads_and_prototypes(self):
        self.assertIn("ready-signed-identity-records", held(83))
        self.assertIn("ready-provider-registry", held(84))
        self.assertIn("ready-offline-degraded", held(85))
        self.assertNotIn("ready-updates-migration", held(82))
        self.assertNotIn("ready-memory-anchors", held(83))

    def test_handoffs_are_required_for_their_own_tasks(self):
        for epic, task, prereq, handoff in (
            (84, "routing-policies", "provider-registry", "routing-policy-approved"),
            (84, "rehydration-attribution", "provider-registry", "identity-records-handoff-approved"),
            (85, "overflow-reinjection", "model-swap-continuity", "rehydration-handoff-approved"),
            (85, "cross-device-continuity", "model-swap-continuity", "identity-restore-handoff-approved"),
        ):
            with self.subTest(task=task):
                done, ready = "completed-" + prereq, "ready-" + task
                self.assertNotIn(ready, held(epic, done))
                self.assertNotIn(ready, held(epic, handoff))
                self.assertIn(ready, held(epic, done, handoff))
