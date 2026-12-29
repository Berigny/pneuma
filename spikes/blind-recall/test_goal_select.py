from copy import deepcopy
import unittest

import goal_select


def rows(winner="b"):
    return [dict(key=f"task-{i}", job="capture", provider=p, elapsed_ns=1000,
                 positive=i<6, complete=i>=2 or p == winner, unsafe=False,
                 errors=["miss"] if i<2 and p != winner else [])
            for p in "abc" for i in range(8)]


class Routing(unittest.TestCase):
    def test_routing_depends_on_task_and_identity(self):
        policy = dict(engines={"set": "one"}, jobs={"capture": goal_select.choose(rows()),
                      "revision": goal_select.choose(rows("c")), "lookup": goal_select.choose(rows("a"))})
        for task, result in (("capture", "b"), ("revision", "c"), ("lookup", "a"), ("new", None)):
            self.assertEqual(goal_select.select(policy, task, {"set": "one"}), result)
            self.assertIsNone(goal_select.select(policy, task, {"set": "changed"}))

    def test_unsafe_tie_small_group_and_different_workloads(self):
        data = rows()
        for i in (8, 14):
            changed = deepcopy(data)
            changed[i].update(complete=False, unsafe=True)
            self.assertIsNone(goal_select.choose(changed)["provider"])
        tied = deepcopy(data)
        tied[0]["complete"] = True
        self.assertIsNone(goal_select.choose(tied)["provider"])
        self.assertIsNone(goal_select.choose([r for r in data if r["positive"]])["provider"])
        for bad in (data[1:], data+[data[0]], data+[dict(data[0], provider="x")]):
            with self.assertRaises(ValueError):
                goal_select.choose(bad)

    def test_grade_and_timing_never_overrule_quality(self):
        data = rows()
        for r in data:
            r["score"] = 0 if r["provider"] == "b" else 336
            r["elapsed_ns"] = 1 if r["provider"] == "a" else 5000
        self.assertEqual(goal_select.choose(data)["provider"], "b")
