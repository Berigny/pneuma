"""Tests of the client probe, the chat driver and compare.py, on synthetic
payloads only. No client runs here.

    python3 -B -m unittest discover -s spikes/clients -p test_compare.py -v

CI's vectors job runs these, so a record can cite them from its report.
"""

import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools"))

import chats  # noqa: E402
import check_workflow  # noqa: E402
import compare  # noqa: E402
import probe_hook  # noqa: E402

# The vectors job's step that runs these tests.
STEP = ("python3 -I tools/test_report.py run python3 -B -m unittest discover -s spikes/clients"
        " -p test_compare.py -v")
# Planted in every synthetic text; the report must never contain it.
SENTINEL = "zebracornflake"
SESSION = "00000000-0000-4000-8000-000000000001"


def event(name, **fields):
    e = {"session_id": SESSION, "transcript_path": "", "cwd": "/synthetic", "hook_event_name": name}
    e.update(fields)
    return e


class Payloads:
    """A synthetic run folder, written through the probe's own writer."""

    def __init__(self, root, run):
        self.root, self.run, self.ns = Path(root), run, 1_000_000_000

    def add(self, e, step_ms=10):
        self.ns += step_ms * 1_000_000
        probe_hook.write(str(self.root), self.run, json.dumps(e), self.ns)
        return self.ns

    def display(self, prompt, message, parts, turn="t-1"):
        for i, delta in enumerate(parts):
            self.add(event("MessageDisplay", prompt_id=prompt, turn_id=turn, message_id=message,
                           index=i, final=i == len(parts) - 1, delta=delta))

    def stop(self, prompt, text, active=False):
        return self.add(event("Stop", prompt_id=prompt, stop_hook_active=active, last_assistant_message=text))

    def cli(self, result, ended_ns):
        folder = self.root / self.run
        (folder / "cli.json").write_text(json.dumps({
            "format": compare.CLI, "run": self.run, "exit": 0, "how": "start",
            "started_ns": 0, "ended_ns": ended_ns,
            "answer": {"result": result, "session_id": SESSION, "is_error": False}}), encoding="utf-8")


def stops(lines):
    return [dict(kv.split("=", 1) for kv in l.split()[1:]) for l in lines if l.startswith("stop ")]


class Normalisation(unittest.TestCase):
    def test_matches_every_normalise_vector(self):
        cases = json.loads((ROOT / "spikes/vectors/match/normalise.json").read_text(encoding="utf-8"))["cases"]
        seen = set()
        def text(v):
            return bytes.fromhex(v["utf8_hex"]).decode("utf-8") if isinstance(v, dict) else v

        for case in cases:
            if "text" not in case["input"]:
                continue  # a check of the evidence set's step names, not a text
            norm = case["input"]["norm"]
            want = text(case["expect"]["normalised"])
            with self.subTest(case["name"]):
                self.assertEqual(compare.normalise(text(case["input"]["text"]), norm), want)
            seen.add(norm)
        self.assertEqual(seen, {"compare", "witness"})

    def test_witness_trims_spaces_and_line_feeds_only(self):
        self.assertEqual(compare.normalise(" \n a  b\r\n \n"), "a b")
        self.assertEqual(compare.normalise("\ta\t"), "\ta\t")
        self.assertEqual(compare.normalise(" a ", "compare"), " a ")
        with self.assertRaises(ValueError):
            compare.normalise("a", "quote")

    def test_first_diff(self):
        self.assertIsNone(compare.first_diff(b"abc", b"abc"))
        self.assertEqual(compare.first_diff(b"abc", b"abd"), 2)
        self.assertEqual(compare.first_diff(b"ab", b"abc"), 2)
        self.assertEqual(compare.first_diff(b"", b"a"), 0)
        self.assertEqual(compare.verdict("é", "e"), "differ@0")
        self.assertEqual(compare.verdict("aéb", "aéc"), "differ@3")


class Compare(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.runs = Path(self.tmp.name) / "runs"

    def tearDown(self):
        self.tmp.cleanup()

    def report(self):
        return compare.report(self.runs, read_transcripts=False)

    def test_equal_display_and_stop(self):
        p = Payloads(self.runs, "plain-p1")
        p.add(event("UserPromptSubmit", prompt_id="p-1", prompt=SENTINEL))
        p.display("p-1", "m-1", ["%s one\n" % SENTINEL, "two"])
        end = p.stop("p-1", "%s one\ntwo" % SENTINEL)
        p.cli("%s one\ntwo" % SENTINEL, end + 50_000_000)
        lines = self.report()
        [row] = stops(lines)
        self.assertEqual((row["raw"], row["witness"], row["display_whole"]), ("equal", "equal", "true"))
        self.assertEqual(row["display_bytes"], row["stop_bytes"])
        self.assertEqual(row["after_display_ms"], "10")
        self.assertEqual(row["before_exit_ms"], "50")
        answer = [l for l in lines if l.startswith("answer ")]
        self.assertIn("raw=equal", answer[0])
        self.assertIn("latency pass bound_ms=2000", lines)

    def test_a_trailing_line_feed_differs_raw_but_not_after_the_witness_normalisation(self):
        p = Payloads(self.runs, "plain-p2")
        p.display("p-2", "m-2", ["%s\n" % SENTINEL, ""])
        p.stop("p-2", SENTINEL)
        [row] = stops(self.report())
        self.assertEqual(row["raw"], "differ@%d" % len(SENTINEL))
        self.assertEqual(row["witness"], "equal")

    def test_a_changed_word_differs_after_the_witness_normalisation(self):
        p = Payloads(self.runs, "plain-p3")
        p.display("p-3", "m-3", ["ab %s" % SENTINEL])
        p.stop("p-3", "ab X%s" % SENTINEL)
        [row] = stops(self.report())
        self.assertEqual((row["raw"], row["witness"]), ("differ@3", "differ@3"))

    def test_a_repeated_stop_is_compared_against_the_message_shown_before_it(self):
        p = Payloads(self.runs, "repeat-stop-r1")
        p.display("p-4", "m-4", ["one"])
        p.stop("p-4", "one")
        p.display("p-4", "m-5", ["one\n", "done"])
        p.stop("p-4", "one\ndone", active=True)
        rows = stops(self.report())
        self.assertEqual([r["stop_active"] for r in rows], ["false", "true"])
        self.assertEqual([r["display"] for r in rows], ["m-4", "m-5"])
        self.assertEqual([r["raw"] for r in rows], ["equal", "equal"])

    def test_a_missing_flush_marks_the_display_not_whole(self):
        p = Payloads(self.runs, "plain-p5")
        p.add(event("MessageDisplay", prompt_id="p-5", turn_id="t", message_id="m-6", index=1, final=True,
                    delta=SENTINEL))
        p.stop("p-5", SENTINEL)
        [row] = stops(self.report())
        self.assertEqual(row["display_whole"], "false")

    def test_no_display_and_a_late_stop(self):
        p = Payloads(self.runs, "gap-g2")
        p.stop("p-6", SENTINEL)
        p.display("p-7", "m-7", ["x"])
        p.add(event("Stop", prompt_id="p-7", stop_hook_active=False, last_assistant_message="x"), step_ms=2500)
        lines = self.report()
        rows = stops(lines)
        self.assertEqual(rows[0]["display"], "none")
        self.assertNotIn("raw", rows[0])
        self.assertIn("latency fail bound_ms=2000", lines)

    def test_fields_and_values_name_no_model_and_no_text(self):
        p = Payloads(self.runs, "lineage-l1")
        p.add(event("SessionStart", source="startup", model="%s-model" % SENTINEL))
        p.add(event("UserPromptSubmit", prompt_id="p-8", prompt=SENTINEL, source="sdk"))
        p.add(event("StopFailure", prompt_id="p-8", error="rate_limit", last_assistant_message=SENTINEL,
                    effort={"level": "low"}))
        lines = self.report()
        self.assertIn("fields SessionStart cwd,hook_event_name,model,session_id,source,transcript_path", lines)
        self.assertIn("values SessionStart.model given=1", lines)
        self.assertIn("values UserPromptSubmit.source sdk=1", lines)
        self.assertIn("fields StopFailure cwd,effort,effort.level,error,hook_event_name,"
                      "last_assistant_message,prompt_id,session_id,transcript_path", lines)
        self.assertIn("latency not-run bound_ms=2000", lines)

    def test_the_report_never_holds_chat_text(self):
        p = Payloads(self.runs, "tool-t1")
        p.add(event("UserPromptSubmit", prompt_id="p-9", prompt=SENTINEL))
        p.add(event("PreToolUse", prompt_id="p-9", tool_name="Read", tool_input={"file_path": SENTINEL}))
        p.display("p-9", "m-9", [SENTINEL + "\n", SENTINEL])
        end = p.stop("p-9", SENTINEL + " " + SENTINEL)
        p.cli(SENTINEL, end)
        transcript = Path(self.tmp.name) / "t.jsonl"
        transcript.write_text(json.dumps({"type": "user", "promptId": "p-9", "sessionId": SESSION,
                                          "message": {"content": SENTINEL}}) + "\n", encoding="utf-8")
        p.add(event("SessionEnd", reason="other", transcript_path=str(transcript)))
        out = io.StringIO()
        with mock.patch("sys.stdout", out):
            self.assertEqual(compare.main(["--runs", str(self.runs.parent)]), 0)
        self.assertNotIn(SENTINEL, out.getvalue())
        self.assertIn("transcript session=%s prompts=1 missed=0" % SESSION, out.getvalue())


class Transcript(unittest.TestCase):
    def entry(self, n, parent, session=SESSION, **more):
        e = {"type": "user", "uuid": "u-%d" % n, "parentUuid": parent, "promptId": "p-%d" % n,
             "sessionId": session, "promptSource": "sdk", "turnOrigin": "sdk",
             "turnPosition": {"promptIndex": n, "turnIndex": n + 1}, "message": {"content": SENTINEL}}
        e.update(more)
        return e

    def test_counts_missed_prompts_gaps_rewinds_and_copied_history(self):
        entries = [
            self.entry(0, None, session="00000000-0000-4000-8000-0000000000ff"),
            {"type": "assistant", "uuid": "a-0", "parentUuid": "u-0", "sessionId": SESSION,
             "message": {"model": SENTINEL, "content": []}},
            self.entry(1, "a-0"),
            self.entry(3, "a-0", forkedFromSessionId="x"),
            {"type": "user", "uuid": "r-1", "parentUuid": "u-3", "promptId": "p-3", "sessionId": SESSION,
             "message": {"content": [{"type": "tool_result", "content": SENTINEL}]}},
            {"type": "user", "uuid": "m-1", "promptId": "p-9", "isMeta": True, "sessionId": SESSION},
        ]
        c = compare.transcript_counts(entries, SESSION, {"p-0", "p-3"})
        self.assertEqual(c["prompts"], 3)
        self.assertEqual(c["missed"], 1)
        self.assertEqual((c["prompt_index"], c["index_gaps"]), ("0..3", 1))
        self.assertEqual(c["sharing_parent"], 2)
        self.assertEqual(c["other_session_entries"], 1)
        self.assertEqual(c["lineage_fields"], "forkedFromSessionId")
        self.assertEqual(c["origin_fields"], "promptSource,turnOrigin")
        self.assertEqual(c["model_field"], "message.model")
        self.assertEqual(compare.origin_values(entries), {"sdk/sdk": 3})

    def test_a_rewind_shows_as_a_branch_and_a_repeated_turn_number(self):
        def prompt(n, parent, turn):
            return {"type": "user", "uuid": "u-%d" % n, "parentUuid": parent, "promptId": "p-%d" % n,
                    "sessionId": SESSION, "turnPosition": {"promptIndex": 0, "turnIndex": turn},
                    "message": {"content": SENTINEL}}
        entries = [
            prompt(1, None, 1),
            {"type": "assistant", "uuid": "a-1", "parentUuid": "u-1", "sessionId": SESSION, "message": {}},
            {"type": "system", "uuid": "s-1", "parentUuid": "a-1", "sessionId": SESSION},
            prompt(2, "s-1", 2),
            prompt(3, "a-1", 2),
            prompt(5, "u-3", 5),
        ]
        c = compare.transcript_counts(entries, SESSION, {"p-1", "p-2", "p-3", "p-5"})
        self.assertEqual((c["prompt_index"], c["index_gaps"]), ("0..0", 0))
        self.assertEqual((c["turn_index"], c["turn_gaps"], c["turn_repeats"]), ("1..5", 2, 1))
        self.assertEqual((c["branch_points"], c["sharing_parent"]), (1, 0))
        self.assertEqual((c["shared_entries"], c["shared_with"]), (0, "none"))

    def test_copied_history_is_counted_by_uuid_with_the_session_that_holds_it(self):
        other = "00000000-0000-4000-8000-0000000000ee"
        entries = [{"type": "user", "uuid": "u-1", "promptId": "p-1", "sessionId": SESSION,
                    "message": {"content": SENTINEL}},
                   {"type": "assistant", "uuid": "a-1", "parentUuid": "u-1", "sessionId": SESSION}]
        c = compare.transcript_counts(entries, SESSION, {"p-1"}, {"u-1": {other}, "a-1": {other}})
        self.assertEqual((c["shared_entries"], c["shared_with"], c["other_session_entries"]), (2, other, 0))

    def test_the_report_names_the_session_a_transcript_shares_entries_with(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.check_shared_report(Path(tmp))

    def check_shared_report(self, root):
        runs = root / "runs"
        other = "00000000-0000-4000-8000-0000000000ee"
        for name, session in (("a-1", SESSION), ("b-1", other)):
            transcript = root / (session + ".jsonl")
            transcript.write_text(json.dumps({"type": "user", "uuid": "u-shared", "promptId": "p-" + name,
                                              "sessionId": session, "message": {"content": SENTINEL}}) + "\n",
                                  encoding="utf-8")
            (runs / name).mkdir(parents=True)
            (runs / name / "1-1-UserPromptSubmit.json").write_text(json.dumps({
                "format": "pneuma-client-probe/0", "run": name, "received_ns": 1,
                "input": {"hook_event_name": "UserPromptSubmit", "session_id": session, "prompt_id": "p-" + name,
                          "transcript_path": str(transcript), "prompt": SENTINEL}}), encoding="utf-8")
        text = "\n".join(compare.report(runs))
        self.assertNotIn(SENTINEL, text)
        self.assertIn("shared_entries=1 shared_with=%s" % other, text)
        self.assertIn("shared_entries=1 shared_with=%s" % SESSION, text)

    def test_a_transcript_with_no_index_says_so(self):
        c = compare.transcript_counts([{"type": "user", "promptId": "p", "message": {"content": "x"}}],
                                      SESSION, set())
        self.assertEqual((c["prompt_index"], c["index_gaps"], c["missed"]), ("not-given", 0, 1))
        self.assertEqual((c["turn_index"], c["turn_gaps"], c["turn_repeats"]), ("not-given", 0, 0))
        self.assertEqual(c["model_field"], "not-given")


class Probe(unittest.TestCase):
    def run_probe(self, out, e, **env):
        full = {"PATH": os.environ.get("PATH", ""), "PNEUMA_PROBE_OUT": out, "PNEUMA_PROBE_RUN": "r"}
        full.update(env)
        return subprocess.run([sys.executable, "-I", "-S", str(HERE / "probe_hook.py")],
                              input=json.dumps(e).encode(), env=full, capture_output=True, check=True)

    def test_writes_one_payload_and_answers_nothing(self):
        with tempfile.TemporaryDirectory() as out:
            done = self.run_probe(out, event("Stop", stop_hook_active=False))
            self.assertEqual(done.stdout, b"")
            [path] = list(Path(out, "r").iterdir())
            self.assertTrue(path.name.endswith("-Stop.json"))
            record = json.loads(path.read_text(encoding="utf-8"))
            self.assertEqual(record["format"], compare.PROBE)
            self.assertEqual(record["input"]["hook_event_name"], "Stop")

    def test_blocks_only_the_first_stop_when_asked(self):
        with tempfile.TemporaryDirectory() as out:
            first = self.run_probe(out, event("Stop", stop_hook_active=False), PNEUMA_PROBE_BLOCK_STOP="1")
            self.assertEqual(json.loads(first.stdout)["decision"], "block")
            again = self.run_probe(out, event("Stop", stop_hook_active=True), PNEUMA_PROBE_BLOCK_STOP="1")
            self.assertEqual(again.stdout, b"")
            other = self.run_probe(out, event("MessageDisplay"), PNEUMA_PROBE_BLOCK_STOP="1")
            self.assertEqual(other.stdout, b"")
            self.assertEqual(len(list(Path(out, "r").iterdir())), 3)

    def test_off_writes_nothing(self):
        with tempfile.TemporaryDirectory() as out:
            self.run_probe(out, event("Stop"), PNEUMA_PROBE_OFF="1")
            self.assertFalse(Path(out, "r").exists())

    def test_names_are_safe(self):
        self.assertEqual(probe_hook.safe_name("../a b"), "___a_b")
        self.assertEqual(probe_hook.safe_name(""), "unnamed")


class Chats(unittest.TestCase):
    def test_refuses_a_root_inside_a_work_tree(self):
        with self.assertRaises(SystemExit):
            chats.check_root(ROOT / "target" / "probe")
        with tempfile.TemporaryDirectory() as tmp:
            if not chats.inside_work_tree(Path(tmp).resolve()):
                self.assertEqual(chats.check_root(Path(tmp)), Path(tmp).resolve())

    def test_the_probe_is_on_every_event_and_only_in_the_project(self):
        probe = Path("/throwaway/.claude/probe_hook.py")
        s = chats.settings(probe)
        self.assertEqual(sorted(s), ["hooks"])
        self.assertEqual(sorted(s["hooks"]), sorted(chats.EVENTS))
        for name, [entry] in s["hooks"].items():
            self.assertEqual(entry.get("matcher"), "*" if name in chats.TOOL_EVENTS else None)
            self.assertEqual(entry["hooks"][0]["command"], "python3 -I -S " + json.dumps(str(probe)))

    def test_the_client_gets_no_host_or_session_variable(self):
        env = chats.clean_env({"HOME": "/h", "PATH": "/p", "CLAUDECODE": "1", "CLAUDE_CODE_SESSION_ID": "x",
                               "ANTHROPIC_BASE_URL": "http://127.0.0.1:1"})
        self.assertEqual(env, {"HOME": "/h", "PATH": "/p"})

    def test_commands_keep_the_person_s_settings_out(self):
        sessions, ends = {"a": SESSION}, {"e1": "u-1"}
        for step in (s for c in chats.CHATS for s in c["steps"]):
            args = chats.command("claude", step, sessions, ends)
            with self.subTest(step["step"]):
                self.assertEqual(args[1:3], ["-p", step["prompt"]])
                i = args.index("--setting-sources")
                self.assertEqual(args[i + 1], "project")
                self.assertIn("--strict-mcp-config", args)

    def test_the_chats_stay_under_the_invocation_budget(self):
        self.assertLessEqual(chats.invocations(), 30)
        hows = {s["how"] for c in chats.CHATS for s in c["steps"]}
        self.assertEqual(hows, {"start", "resume", "fork", "continue", "rewind"})


class Ci(unittest.TestCase):
    def test_ci_s_vectors_job_runs_these_tests(self):
        jobs = check_workflow.load((ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8"))["jobs"]
        job = jobs["vectors"]
        for key in ("if", "continue-on-error"):
            self.assertNotIn(key, job)
        steps = [s for s in job["steps"] if s.get("run") == STEP]
        self.assertEqual(len(steps), 1)
        for key in ("if", "continue-on-error", "shell"):
            self.assertNotIn(key, steps[0])


if __name__ == "__main__":
    unittest.main()
