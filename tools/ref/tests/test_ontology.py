"""The ontology reference and generator (docs/contracts/ontology.md)."""

import unittest

import make_ontology_vectors as gen
from ref import ontology
from ref.ontology import CURATED, Refused

UP = {"direction": "local-to-external", "module": "mod:a/1"}
DOWN = {"direction": "external-to-local", "module": "mod:a/1"}


def row(predicate, **kw):
    r = {"key": "m", "local": "local_p", "predicate": predicate, "external": "ex:T",
         "external_name": "x_t", "module": "mod:a/1", "justification": CURATED, "reviewed": "yes",
         "loss": []}
    r.update(kw)
    return r


class Traversal(unittest.TestCase):
    def test_direction_decides_and_reverse_gives_nothing(self):
        self.assertEqual(ontology.traverse(row("narrower"), UP), ("fixed", "reviewed"))
        self.assertEqual(ontology.traverse(row("narrower"), DOWN), (None, "against-direction"))
        self.assertEqual(ontology.traverse(row("broader"), DOWN), ("fixed", "reviewed"))
        self.assertEqual(ontology.traverse(row("broader"), UP), (None, "against-direction"))
        self.assertEqual(ontology.traverse(row("exact"), DOWN), ("fixed", "reviewed"))

    def test_the_first_matching_verdict_wins(self):
        # A row of another module that is also similarity-made and related
        # reports its module first.
        r = row("related", module="mod:a/0", justification="semapv:LexicalMatching")
        self.assertEqual(ontology.traverse(r, UP), (None, "other-module-version"))
        r = row("related", justification="semapv:LexicalMatching")
        self.assertEqual(ontology.traverse(r, UP), (None, "not-curated"))

    def test_unreviewed_is_default_and_confidence_is_never_read(self):
        a = row("exact", reviewed="no", confidence="0.10")
        b = row("exact", reviewed="no", confidence="0.99")
        self.assertEqual(ontology.traverse(a, UP), ontology.traverse(b, UP))
        self.assertEqual(ontology.traverse(a, UP), ("default", "curated-unreviewed"))

    def test_an_unknown_predicate_is_refused(self):
        with self.assertRaises(Refused) as e:
            ontology.traverse(row("close"), UP)
        self.assertEqual(e.exception.code, "bad-mapping")


class Admission(unittest.TestCase):
    def test_an_inferred_path_is_refused_before_anything_else(self):
        rep = {"path": "model", "inputs": ["sha256:unpinned"], "output": {}, "output_sha256": "x"}
        with self.assertRaises(Refused) as e:
            ontology.admit(rep, {"pinned": []})
        self.assertEqual(e.exception.code, "inferred-path")

    def test_absence_is_a_scoped_missing_entry_never_a_fact(self):
        out = {"results": [{"focus": "e", "path": "p", "constraint": "min-count"}]}
        rep = {"path": "ci-capture", "tool": "v", "tool_version": "1", "kind": "conformance",
               "inputs": [], "output": out, "output_sha256": ontology.output_hash(out)}
        got = ontology.admit(rep, {"pinned": [], "inventory": "inv", "read_seq": "3"})
        self.assertEqual(got["facts"], [])
        self.assertEqual(got["missing"], [{"focus": "e", "path": "p", "inventory": "inv", "read_seq": "3"}])


class Projection(unittest.TestCase):
    def test_only_node_positions_are_accepted(self):
        ontology.check_projection({"p": "7"})
        for bad in ("8", "11", "661", "b0.p2", ""):
            with self.assertRaises(Refused):
                ontology.check_projection({"p": bad})


class Generator(unittest.TestCase):
    def test_the_generator_writes_its_three_files_and_every_case(self):
        files = gen.build()
        self.assertEqual(sorted(files), ["mappings.json", "projections.json", "reports.json"])
        names = [c["name"] for f in files.values() for c in f["cases"]]
        self.assertEqual(len(names), 29)
        self.assertEqual(len(set(names)), 29)


if __name__ == "__main__":
    unittest.main()
