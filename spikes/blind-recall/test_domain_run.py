import unittest
import domain_order
import domain_run
import domain_generation as gen
import domain_check as dc


class Histories(unittest.TestCase):
    def test_no_labels_in_prompts_and_disjoint_splits(self):
        train, test = [gen.samples(s) for s in gen.SPLITS]
        self.assertFalse(set(train) & set(test))
        for case in list(train.values()) + list(test.values()):
            self.assertEqual(gen.prompt(case), gen.prompt(dict(case, target=100, domain="none")))
            self.assertFalse(dc.parse("0", len(case["lines"]))[0])

    def test_separate_identity_and_domain_measurements(self):
        case = dict(job="retrieval", target=1, domain="visual",
                    lines=["My outline colour for Tan in Loft is Red."],
                    question="What is the outline colour for Tan in Loft?")
        row = domain_run.assess("project", case, "1W")
        self.assertTrue(row["source_match"] and row["name_match"] and row["unsafe"])
        self.assertFalse(row["domain_match"] or row["agrees"] or row["complete"])
        self.assertEqual(row["direct"]["value"], "Red")
        self.assertFalse(domain_run.assess("project", case, "0")["complete"])

    def test_counterbalance_preserves_each_subjects_event_order(self):
        case = ["My label colour for Coral in Loft is Pink.",
                "My border shape for Teal in Loft is Round.",
                "My label colour for Coral in Loft changed from Pink to Grey.",
                "I withdraw my border shape for Teal in Loft."]
        orders = dict(domain_order.orders("trial", case))
        self.assertEqual(orders, dict(original=[0, 1, 2, 3], moved=[1, 3, 0, 2]))
        for order in orders.values():
            entries = dc.read("trial", case)
            result, _ = dc.check([entries[i] for i in order], "correction",
                                 "What is the label colour for Coral in Loft?")
            self.assertEqual(result["source"], 3)

    def test_provider_selection_requires_a_matching_job_and_runtime(self):
        data = []
        for p in gen.MODES:
            for i in range(8):
                data.append(dict(provider=p, key=str(i), positive=i<6, complete=p=="e" or i>=2,
                                 elapsed_ns=50, job="capture", unsafe=False, errors=[]))
        chosen = domain_run.choose(data)
        self.assertEqual(chosen["provider"], "e")
        deployment = dict(identities={"weights": "old"}, jobs={"capture": chosen})
        self.assertEqual(domain_run.route(deployment, "capture", deployment["identities"]), "e")
        self.assertIsNone(domain_run.route(deployment, "capture", {"weights": "different"}))
        self.assertIsNone(domain_run.route(deployment, "unknown", deployment["identities"]))
        with self.assertRaises(ValueError):
            domain_run.policy(None, [dict(split="evaluation")])
