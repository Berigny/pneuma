"""Version ids, compatibility and bounds of design §12, on synthetic vectors."""

import json
import re
import unittest

from ref import ROOT, cases, reason, screen, similar, vault


def fixture(file, name):
    vector = json.loads((ROOT / "spikes" / "vectors" / file).read_bytes())
    return next(case for case in vector["cases"] if case["name"] == name)


def open_key_file(data):
    return vault.open_keys(bytes.fromhex(data["file"]), int(data["generation"]), bytes.fromhex(data["kek"]))


class Inventory(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        design = (ROOT / "docs" / "design.md").read_text(encoding="utf-8")
        table = design.split("### Versioned readers and bounds\n", 1)[1].split("\n### ", 1)[0]
        cls.rows = {row[0]: row[1:] for row in map(cases.cells, table.splitlines()) if len(row) == 3}

    def versions(self, area):
        return tuple(re.findall(r"`([^`]+)`", self.rows[area][0]))

    def test_engine_versions_and_unknown_id(self):
        self.assertEqual(self.versions("Rule engine"), ("pneuma-reason/0", "pneuma-reason/1"))
        self.assertEqual(self.versions("Rule engine"), reason.ENGINES)
        for name, engine in zip(("X32", "X32-status"), reason.ENGINES, strict=True):
            source = "\n".join(fixture("reason/conformance.json", name)["input"]["rules"]) + "\n"
            self.assertEqual(reason.parse_toml(source).engine, engine)
        unknown = fixture("reason/lints.json", "P6")["input"]["rules"]
        with self.assertRaises(reason.LoadError) as error:
            reason.parse_toml("\n".join(unknown) + "\n")
        self.assertEqual(error.exception.codes, ["wrong-engine"])

    def test_key_versions_and_unknown_id(self):
        versions = self.versions("Vault keys")
        self.assertEqual(versions, ("pneuma-keys/0", "pneuma-keys/1"))
        file = "vault/keys.json"
        for name, version, has_store_seed in (
            ("V22-new-file-three-data-keys", versions[0], False),
            ("V23-next-generation-drops-a-key", versions[0], False),
            ("V40-new-file-with-the-store-key", versions[1], True),
            ("V41-next-generation-keeps-the-store-key", versions[1], True),
        ):
            with self.subTest(name):
                keys, _ = open_key_file(fixture(file, name)["expect"])
                self.assertEqual(keys.format().decode("ascii"), version)
                self.assertEqual(keys.store is not None, has_store_seed)
        with self.assertRaises(vault.VaultError) as error:
            open_key_file(fixture(file, "V26-other-format")["input"])
        self.assertEqual(error.exception.code, "bad-format")

    def test_snapshot_versions_and_unknown_id(self):
        versions = self.versions("Index snapshot")
        self.assertEqual(versions, ("pneuma-snapshot/0", "pneuma-snapshot/1"))
        self.assertEqual(versions, (vault.SNAPSHOT_FORMAT.decode("ascii"), vault.PIECES_FORMAT.decode("ascii")))
        file = "vault/snapshot.json"
        for name in ("V46-an-empty-body-is-one-empty-piece", "V48-five-bytes"):
            with self.subTest(name):
                case = fixture(file, name)
                given, sealed = case["input"], bytes.fromhex(case["expect"]["file"])
                self.assertTrue(sealed.startswith(vault.PIECES_FORMAT + b"\x00"))
                seq, body = vault.open_pieces(sealed, bytes.fromhex(given["role"]["utf8_hex"]),
                                              bytes.fromhex(given["context"]["utf8_hex"]), bytes.fromhex(given["key"]))
                self.assertEqual(str(seq), given["seq"])
                self.assertEqual(body, vault.Seeded(bytes.fromhex(given["body"]["seed"])).draw(len(body)))
                self.assertEqual(str(len(body)), given["body"]["length"])
                # The first format's id on the same bytes is another format.
                old = vault.SNAPSHOT_FORMAT + sealed[len(vault.PIECES_FORMAT):]
                with self.assertRaises(vault.VaultError) as error:
                    vault.open_pieces(old, b"exact-index", b"", bytes.fromhex(given["key"]))
                self.assertEqual(error.exception.code, "bad-format")
        self.assertEqual(fixture(file, "V59-the-first-format-s-id")["error"], "bad-format")

    def test_anchor_versions_and_unknown_id(self):
        versions = self.versions("Vault anchor")
        self.assertEqual(versions, ("pneuma-anchor/0", "pneuma-anchor/1", "pneuma-anchor/2"))
        self.assertEqual(versions, (vault.ANCHOR_FORMAT_0, vault.ANCHOR_FORMAT_1, vault.ANCHOR_FORMAT))
        file = "vault/anchor-file.json"
        layouts = (
            (fixture(file, "A25-anchor-0-still-read")["input"]["anchor_file"], False, False),
            (fixture(file, "A43-anchor-1-still-read")["input"]["anchor_file"], True, False),
            (fixture(file, "A44-acts-listed")["expect"]["file"], True, True),
        )
        for version, (text, has_tombstones, has_acts) in zip(versions, layouts, strict=True):
            with self.subTest(version):
                self.assertEqual(json.loads(text)["v"], version)
                anchor = vault.parse_anchor(text.encode("utf-8"))
                self.assertEqual(anchor.tombstones is not None, has_tombstones)
                self.assertEqual(anchor.acts is not None, has_acts)
        with self.assertRaises(vault.VaultError) as error:
            vault.parse_anchor(b'{"v":"pneuma-anchor/3"}')
        self.assertEqual(error.exception.code, "bad-format")

    def test_malformed_anchor_versions_are_bad_format(self):
        for name in ("A17-version-array", "A17-version-object"):
            with self.subTest(case=name):
                case = fixture("vault/anchor-file.json", name)
                self.assertEqual(case["error"], "bad-format")
                with self.assertRaises(vault.VaultError) as error:
                    vault.parse_anchor(case["input"]["file"].encode("utf-8"))
                self.assertEqual(error.exception.code, case["error"])

    def test_similarity_identity_bounds_and_order(self):
        self.assertEqual(self.versions("Similarity"), ("pneuma-similar-test/1", "pneuma-similar-index/1"))
        model, index = self.versions("Similarity")
        self.assertEqual(index, similar.INDEX_HEADER)
        self.assertEqual((similar.BUCKETS, similar.MAX_WORDS, similar.LIMIT), (64, 1 << 24, 5))
        for value in ("64 buckets", "`2^24` words", "Limit `5`"):
            self.assertIn(value, self.rows["Similarity"][1])
        self.assertEqual(similar.version(), f"{model} unicode=17.0.0 buckets=64 max-words=16777216")
        with self.assertRaises(ValueError):
            similar.version(similar.MAX_WORDS + 1)
        tied = {"a": [1, 0], "B": [1, 0], "r": [1, 1]}
        self.assertEqual(similar.search(tied, [1, 0], 0, 3), [("B", 100), ("a", 100), ("r", 70)])

    def test_screen_version_classes_and_exclusions(self):
        self.assertEqual(self.versions("Secret screen"), ("2",))
        self.assertEqual(screen.VERSION, 2)
        self.assertEqual(tuple(item.value for item in screen.Class.ALL),
                         ("private-key", "provider-key", "url-userinfo", "bearer", "jwt", "secret-assign"))
        for name in ("S13-shell-variable", "S14-angle-placeholder", "S15-dummy-word",
                     "S18-commit-hash-kept", "S19-sha256-kept", "S20-citation-kept"):
            with self.subTest(name):
                raw = bytes.fromhex(fixture("screen/cases.json", name)["input"]["bytes"]["utf8_hex"])
                self.assertEqual(screen.redact(raw)["bytes"], raw)
                self.assertFalse(any(screen.leftovers(raw).values()))
