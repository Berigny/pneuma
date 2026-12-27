"""Replay the independent synthetic sets. Only write into a new output directory."""
import argparse
import json
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ARMS = ("window", "notes", "lexical", "projected", "sketch", "guarded")


def execute(root, out, milestone=False, reviewed=None):
    frozen = json.loads((HERE / "frozen.json").read_text("utf-8"))
    split = "sealed" if milestone else "dev"
    sys.path.insert(0, str(HERE))
    try:
        from read import build_id, digest
    finally:
        sys.path.pop(0)
    if milestone and reviewed != build_id():
        raise ValueError("a milestone requires the reviewed implementation digest")
    # No key access here. Both public inputs must belong to this split.
    for author, hashes in frozen.items():
        source = f"{split}.jsonl"
        if digest(root / author / source) != hashes[source]:
            raise ValueError("unexpected public input")
    out.mkdir(parents=True, exist_ok=False)
    manifests = {}
    for arm in ARMS:
        entries = []
        for author, hashes in frozen.items():
            source, key = f"{split}.jsonl", f"{split}.key.jsonl"
            dest = out / f"{arm}-{author}.jsonl"
            # The reader is a fresh process. It has no key argument or scorer.
            receipt = subprocess.check_output([
                sys.executable, "-I", "-B", str(HERE / "read.py"), str(root / author / source),
                str(dest), "--arm", arm
            ], text=True).strip()
            entries.append(dict(source=str(root / author / source), key=str(root / author / key),
                                predictions=str(dest), receipt_sha256=receipt,
                                source_sha256=hashes[source], key_sha256=hashes[key]))
        manifests[arm] = out / f"{arm}.manifest"
        manifests[arm].write_text(json.dumps(entries, indent=2), encoding="utf-8")

    # No key is read until every arm has issued a receipt.
    for arm, manifest in manifests.items():
        args = [sys.executable, "-I", "-B", str(HERE / "judge.py"), str(manifest)]
        report = subprocess.check_output(args + (["--milestone", "--reviewed", reviewed] if milestone else []))
        (out / f"{arm}.report").write_bytes(report)
        data = json.loads(report)["aggregate"]
        print(arm, data["adoption"]["status"],
              "candidate / returned / supported / exposures",
              *(data["overall"][key]["n"] for key in (
                  "candidate_support", "returned_support", "supported_answers", "disclosures")))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--milestone", action="store_true",
                        help="E67-T08 only, after all seven build records pass")
    parser.add_argument("--reviewed", help="implementation digest from the independently checked pin")
    args = parser.parse_args()
    execute(args.root.resolve(), args.out.resolve(), args.milestone, args.reviewed)
