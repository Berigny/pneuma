"""Enforce the optional milestone batches in development/INITIATION.md.

Run in the scan job's full checkout. A batch is checked at its own base and
pin on every run, independently of the event that brought the records in.
The plan walker still checks each ticket and each of its captures.
"""

from collections import defaultdict
from pathlib import Path
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "development/tools"))
import plan_walk  # noqa: E402

TIERS = {
    "product": ("plugins/pneuma/", "spikes/clients/"),
    "experiment": (
        "spikes/assistant-eval/", "spikes/lasting-facts/", "spikes/render-probe/",
        "spikes/similarity/", "spikes/term-fingerprint/",
    ),
}


def eligible(path, tier):
    """Exact repository-relative directories. Everything else needs full records."""
    return (
        path.startswith(TIERS[tier])
        and "\\" not in path
        and all(part not in ("", ".", "..") for part in path.split("/"))
    )


def changes(root, base, pin):
    """Walk every commit, including merge resolutions and both sides of moves."""
    def git(*args):
        return subprocess.run(
            ["git", "--no-replace-objects", *args], cwd=root, check=True,
            capture_output=True,
        ).stdout

    if git("rev-parse", "--is-shallow-repository").strip() != b"false":
        raise ValueError("full history required")
    git("merge-base", "--is-ancestor", base, pin)
    git("merge-base", "--is-ancestor", pin, "HEAD")
    raw = git("log", "--raw", "--diff-merges=first-parent", "--format=",
              "--no-renames", "--no-color", "-z", f"{base}..{pin}", "--")
    if not raw or not raw.endswith(b"\0"):
        raise ValueError("missing or empty milestone diff")
    fields = raw[:-1].split(b"\0")
    if len(fields) % 2:
        raise ValueError("incomplete milestone diff")
    paths = set()
    for info, path in zip(fields[::2], fields[1::2]):
        before, after, _, _, _ = info.split()
        if before not in (b":000000", b":100644", b":100755") or after not in (
            b"000000", b"100644", b"100755"
        ):
            raise ValueError("only regular files may be batched")
        paths.add(path.decode("utf-8"))
    return paths


def batches(root):
    groups = defaultdict(list)
    for path in sorted((root / "development/epics").glob("*/tickets/*.md")):
        for _, _, body in plan_walk.blocks(path.read_text(encoding="utf-8")):
            record = tomllib.loads(body)
            if any("batch" in c for c in record.get("claim", [])):
                raise ValueError(f"{path}: put batch before the first claim")
            if "batch" not in record:
                continue
            spec = record["batch"]
            if not isinstance(spec, dict) or set(spec) != {"base", "tier"}:
                raise ValueError(f"{path}: expected batch base and tier")
            base, tier, pin = spec["base"], spec["tier"], record.get("commit")
            if tier not in TIERS or not all(isinstance(s, str) and plan_walk.SHA1.fullmatch(s)
                                            for s in (base, pin)):
                raise ValueError(f"{path}: explicit tier and full base and pin required")
            groups[tier, base, pin].append((path, record))
    return groups


def check(root):
    groups = batches(root)
    for (tier, base, pin), tickets in groups.items():
        paths = changes(root, base, pin)
        for path in sorted(paths):
            if not eligible(path, tier):
                raise ValueError(f"{path!r}: requires full records in a {tier} batch")
        claimed = set()
        common = None
        for ticket, record in tickets:
            claims = record.get("claim")
            if not claims:
                raise ValueError(f"{ticket}: missing claims")
            for claim in claims:
                runs = {c["run"] for c in claim.get("captured", [])
                        if c.get("workflow", "ci") == "ci"}
                common = runs if common is None else common & runs
                arts = claim.get("artifacts", [])
                if not arts or not all(plan_walk.HEX.fullmatch(a.get("sha256", "")) for a in arts):
                    raise ValueError(f"{ticket}: every claim needs pinned artifacts")
                for art in arts:
                    if not eligible(art["path"], tier):
                        raise ValueError(f"{ticket}: artifact outside {tier} tier")
                    claimed.add(art["path"])
        if not common:
            raise ValueError(f"{pin}: no shared CI run across all claims")
        if paths - claimed:
            raise ValueError(f"{pin}: changed files outside the claims: {sorted(paths - claimed)}")
    return len(groups)


if __name__ == "__main__":
    try:
        count = check(ROOT)
        print(f"{count} milestone batches checked. All other records use the full process.")
    except (ValueError, TypeError, KeyError, OSError, subprocess.CalledProcessError) as e:
        sys.exit(f"process tiers: {e}")
