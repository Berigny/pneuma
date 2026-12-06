"""The spike's --check reads its own files and leaves other folders alone."""

import tempfile
import unittest
from pathlib import Path

import make_codes_walks_vectors as spike


class Owned(unittest.TestCase):
    def test_the_spike_owns_its_top_level_files_and_dictionaries_only(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            for rel in ("lattice.json", "stray.json", "dictionaries/pneuma-lattice-0.json",
                        "dictionaries/deeper/x.json", "reason/conformance.json", "grades/x/y.json",
                        "notes.txt", "lattice.json.orig", "dictionaries/readme.md", "dictionaries/deeper/x.csv",
                        ".DS_Store", "dictionaries/.hidden", "dictionaries/.cache/x.json"):
                (out / rel).parent.mkdir(parents=True, exist_ok=True)
                (out / rel).write_text("{}\n", encoding="utf-8")
            # Every file directly in the folder and under dictionaries/,
            # whatever it ends in, but hidden names.
            self.assertEqual(spike.owned(out), {
                "lattice.json", "stray.json", "dictionaries/pneuma-lattice-0.json", "dictionaries/deeper/x.json",
                "notes.txt", "lattice.json.orig", "dictionaries/readme.md", "dictionaries/deeper/x.csv",
            })

    def test_the_committed_spike_files_are_the_eleven_it_writes(self):
        self.assertEqual(len(spike.owned(spike.OUT)), 11)


if __name__ == "__main__":
    unittest.main()
