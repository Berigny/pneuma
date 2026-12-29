from copy import deepcopy
import os
import unittest

import use_trial as use


class Evidence(unittest.TestCase):
    def test_quote_requires_unique_return_and_is_not_common(self):
        key, q = use.body_id(use.SOURCE), use.FRAGMENTS[0]
        source = {key: use.SOURCE}
        self.assertEqual(use.usage(key, source, source, q), "quote")
        self.assertEqual(use.usage(key, source, source, "See record://"+key), "id")
        self.assertIsNone(use.usage(key, source, source, " ".join(q.split()[:11])))
        self.assertIsNone(use.usage(key, {}, source, q))
        two = dict(source, additional=q)
        self.assertIsNone(use.usage(key, two, two, q))
        self.assertEqual(use.usage(key, source, dict(two, third=q), q), "quote")
        self.assertIsNone(use.usage(key, source, dict(two, third=q, fourth=q), q))
        self.assertIsNone(use.usage(key, source, {key: "edited"}, q))

    @unittest.skipUnless("PNEUMA_EARLY_TRIAL" in os.environ, "isolated bridge required")
    def test_cold_use_and_feedback_are_separate(self):
        data = use.collect(os.environ["PNEUMA_EARLY_TRIAL"])
        result = use.replay(data)
        e = {evt["label"]: evt["grade"] for evt in result["events"]}
        self.assertEqual([e[k]["score"] for k in ("source", "next", "second", "third")],
                         [48, 120, 192, 336])
        self.assertEqual(e["unused"], e["short"])
        self.assertEqual(e["next"], e["unused"])
        self.assertEqual(e["first"], e["repeat"])
        self.assertEqual(e["third"]["counts"]["linked"]+1, e["by_id"]["counts"]["linked"])
        for factor in ("constraint", "adaptation"):
            self.assertEqual(e["by_id"]["counts"][factor], e["third"]["counts"][factor])
        self.assertEqual(result["actual_cold"], "0")
        for field in ("text", "id"):
            bad = deepcopy(data)
            bad["cold"][3][field] = "edited"
            with self.assertRaises(ValueError):
                use.replay(bad)
        altered = deepcopy(data)
        altered["history"][-1]["returned"][0]["text"] = "unbound"
        with self.assertRaises(ValueError):
            use.replay(altered)
