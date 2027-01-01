"""Verifier-side export of one named CI result. Keep the signing service separate.

Run in a trusted verifier checkout. No signing key belongs to the project host.
An independent signer must run this verifier itself before signing its output.
"""
import argparse
import hashlib
import io
import json
import re
import subprocess
import sys
import time
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import plan_walk as walk


def extract(repository, commit, job, test, run_id, fetch, metadata):
    """Reject incomplete runs, other revisions and ambiguous or skipped evidence."""
    cap = {"job": job, "run": run_id, "test": test}
    before = metadata()
    if (before.get("path") != walk.WORKFLOW or before.get("status") != "completed"
            or before.get("conclusion") != "success" or before.get("head_sha") != commit
            or str(before.get("id")) != run_id or before.get("event") not in ("push", "workflow_dispatch")
            or before.get("repository", {}).get("full_name") != repository
            or before.get("head_repository", {}).get("full_name") != repository):
        raise ValueError("Unconfirmed workflow or revision")
    run = fetch(run_id)
    data, why = walk.run_artifact(cap, run, walk.report_name(job))
    if why:
        raise ValueError(why)
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        if archive.namelist().count(walk.REPORT_FILE) != 1 or archive.getinfo(walk.REPORT_FILE).file_size > walk.REPORT_LIMIT:
            raise ValueError("Expected one bounded test report")
        raw = archive.read(walk.REPORT_FILE)
    report = json.loads(raw)
    if (report.get("commit") != commit or str(report.get("attempt")) != str(before["run_attempt"])
            or not report.get("commands") or any(cmd.get("exit") != 0 for cmd in report["commands"])):
        raise ValueError("Unconfirmed report or attempt")
    cap["report"] = hashlib.sha256(raw).hexdigest()
    # Verify exactly the downloaded artifact with the shared plan walker.
    artifact = {"name": walk.report_name(job), "digest": "sha256:" + hashlib.sha256(data).hexdigest(),
                "expired": False, "zip": lambda: data}
    checked = dict(run, artifacts=lambda: [artifact])
    why = walk.verify_capture(cap, commit, lambda _: checked)
    if why:
        raise ValueError(why)
    after = metadata()
    if any(before.get(key) != after.get(key) for key in ("id", "head_sha", "run_attempt", "status", "conclusion", "updated_at")):
        raise ValueError("Run changed during verification")
    issued = int(time.time() * 1000)
    return {"workflow": walk.WORKFLOW, "repository": repository, "issued": issued,
            "expires": issued + 900_000, "conclusion": "success", "reportDigest": cap["report"],
            "report": {"format": walk.REPORT_FORMAT, "commit": commit, "job": job, "run": run_id,
                       "tests": [{"id": test, "result": row["result"]} for row in report["tests"] if row["id"] == test]}}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for param in ("repository", "commit", "run", "job", "test"):
        parser.add_argument(param)
    args = parser.parse_args()
    if (not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", args.repository)
            or not re.fullmatch(r"[a-f0-9]{40}|[a-f0-9]{64}", args.commit)
            or not re.fullmatch(r"[1-9][0-9]{0,19}", args.run)
            or not re.fullmatch(r"[a-zA-Z0-9_-]{1,80}", args.job)
            or not re.fullmatch(r"[ -~]{1,400}", args.test)):
        parser.error("Expected a repository, full commit, run number, job and exact test")
    origin = walk.git("remote", "get-url", "origin").decode().strip()
    if origin not in (f"https://github.com/{args.repository}.git", f"git@github.com:{args.repository}.git"):
        parser.error("Verifier checkout does not match the selected repository")

    def metadata():
        return json.loads(subprocess.check_output(["gh", "api", f"repos/{args.repository}/actions/runs/{args.run}"]))

    result = extract(args.repository, args.commit, args.job, args.test, args.run, walk.github_fetch(), metadata)
    print(json.dumps(result, separators=(",", ":")))


if __name__ == "__main__":
    main()
