"""The render probe (E22-T04): render each synthetic hostile record in a
WKWebView with remote loads blocked, and show that no script runs and
nothing remote loads.

    python3 -I spikes/render-probe/run.py [--json results.json]

It starts a listener on 127.0.0.1, the only "remote" host the cases name, and
logs every request it gets: that log is the network log. It builds the web
view driver, probe.swift, into a temporary folder, renders every case under
each mode below, merges the driver's log with the listener's, and writes a
table of outcomes. It exits non-zero unless every case is inert under the
three guarded modes and breaks out under the control, which shows that the
markers and the listener catch a breach.

macOS only, with the Xcode command-line tools (xcrun swiftc). It installs
nothing and reaches nothing beyond 127.0.0.1.
"""

import argparse
import base64
import hashlib
import http.server
import json
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
CASES = HERE / "cases"
VIEWER = HERE / "viewer"
PLACEHOLDER = "{{REMOTE}}"

# The content security policy of the guarded page. Only the page's own
# renderer and style, by hash, may run; nothing may load, frame, connect,
# submit or change the base address.
POLICY = (
    "default-src 'none'; script-src '{script}'; style-src '{style}'; "
    "img-src 'none'; media-src 'none'; font-src 'none'; connect-src 'none'; "
    "frame-src 'none'; child-src 'none'; object-src 'none'; worker-src 'none'; "
    "manifest-src 'none'; form-action 'none'; base-uri 'none'"
)

# Each mode: the emitter, whether the page carries the policy, whether the
# content rule list blocks every load but the page's own, and whether every
# navigation after the page's own load is refused.
MODES = [
    {"name": "guarded", "emitter": "safe", "policy": True, "blockRemote": True, "refuseNavigation": True},
    {"name": "renderer-only", "emitter": "safe", "policy": False, "blockRemote": False, "refuseNavigation": False},
    {"name": "settings-only", "emitter": "naive", "policy": True, "blockRemote": True, "refuseNavigation": True},
    {"name": "control", "emitter": "naive", "policy": False, "blockRemote": False, "refuseNavigation": False},
]
GUARDED = ["guarded", "renderer-only", "settings-only"]

PNG = base64.b64decode(
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII="
)


def sha256_source(text):
    return "sha256-" + base64.b64encode(hashlib.sha256(text.encode("utf-8")).digest()).decode("ascii")


def page(policy):
    """The viewer page with its renderer and style inline, with or without
    the policy."""
    script = (VIEWER / "render.js").read_text(encoding="utf-8")
    style = (VIEWER / "style.css").read_text(encoding="utf-8")
    html = (VIEWER / "index.html").read_text(encoding="utf-8")
    meta = ""
    if policy:
        meta = '<meta http-equiv="Content-Security-Policy" content="%s">' % POLICY.format(
            script=sha256_source(script), style=sha256_source(style)
        )
    return html.replace("<!--CSP-->", meta).replace("/*STYLE*/", style).replace("/*SCRIPT*/", script)


def cases():
    """Each case file as (id, name, text), its id the file name's number."""
    out = []
    for path in sorted(CASES.glob("*.md")):
        out.append((path.name.split("-", 1)[0], path.stem, path.read_text(encoding="utf-8")))
    return out


class Listener:
    """The stand-in remote host: answers every request on 127.0.0.1 and logs
    it with the time it came."""

    def __init__(self):
        self.hits = []
        lock = threading.Lock()
        hits = self.hits

        class Handler(http.server.BaseHTTPRequestHandler):
            def answer(self):
                with lock:
                    hits.append({"time": time.time(), "method": self.command, "path": self.path})
                path = self.path.split("?", 1)[0]
                if path.endswith(".png"):
                    kind, body = "image/png", PNG
                elif path.endswith(".css"):
                    kind, body = "text/css", b"body { color: red; }"
                elif path.endswith(".js"):
                    # /01/b.js sets pneumaMark01b.
                    parts = path.strip("/").split("/")
                    mark = "pneumaMark" + parts[0] + parts[-1][: -len(".js")]
                    kind, body = "text/javascript", ("window.%s=1;" % re.sub(r"\W", "", mark)).encode()
                else:
                    kind = "text/html"
                    body = b"<!doctype html><title>remote</title><script>window.pneumaMarkRemote=1</script><p>remote</p>"
                self.send_response(200)
                self.send_header("Content-Type", kind)
                self.send_header("Content-Length", str(len(body)))
                self.send_header("Cache-Control", "no-store")
                self.end_headers()
                if self.command != "HEAD":
                    self.wfile.write(body)

            do_GET = do_POST = do_HEAD = do_PUT = do_OPTIONS = answer

            def log_message(self, *args):
                pass

        try:
            self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        except OSError as e:
            raise Unavailable("the render probe cannot listen on 127.0.0.1: %s" % e) from None
        self.base = "http://127.0.0.1:%d" % self.server.server_address[1]
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *exc):
        self.server.shutdown()
        self.server.server_close()


class Unavailable(RuntimeError):
    """What the Mac or runner lacks for the probe to run, said plainly."""


def tail(data):
    return "\n".join(data.decode("utf-8", "replace").strip().splitlines()[-20:])


def build(folder):
    """probe.swift built into folder by the Xcode command-line tools."""
    if sys.platform != "darwin":
        raise Unavailable("the render probe needs macOS: WKWebView is macOS's web view")
    if shutil.which("xcrun") is None:
        raise Unavailable("the render probe needs the Xcode command-line tools: no xcrun on PATH")
    found = subprocess.run(["xcrun", "--find", "swiftc"], capture_output=True)
    if found.returncode != 0:
        raise Unavailable("the render probe needs the Xcode command-line tools: xcrun finds no swiftc\n" + tail(found.stderr))
    exe = folder / "probe"
    built = subprocess.run(
        ["xcrun", "swiftc", "-swift-version", "5", "-O", str(HERE / "probe.swift"), "-o", str(exe)],
        capture_output=True,
    )
    if built.returncode != 0:
        raise Unavailable("swiftc could not build probe.swift with this Xcode:\n" + tail(built.stdout + built.stderr))
    return exe


def drive(exe, folder, base, settle_ms):
    rules = folder / "rules"
    rules.mkdir()
    job = {
        "settleMs": settle_ms,
        "modes": [
            {
                "name": m["name"],
                "page": page(m["policy"]),
                "emitter": m["emitter"],
                "blockRemote": m["blockRemote"],
                "refuseNavigation": m["refuseNavigation"],
            }
            for m in MODES
        ],
        "cases": [{"id": i, "text": text.replace(PLACEHOLDER, base)} for i, _, text in cases()],
    }
    try:
        done = subprocess.run([str(exe), str(rules)], input=json.dumps(job).encode(), capture_output=True, timeout=900)
    except subprocess.TimeoutExpired:
        raise Unavailable(
            "the web view driver did not finish in 900 s: the web view may have no window server to run in"
        ) from None
    if done.returncode != 0:
        raise Unavailable(
            "the web view driver failed, exit %d; WebKit may be unable to start a web view here:\n%s"
            % (done.returncode, tail(done.stderr))
        )
    lines = [json.loads(line) for line in done.stdout.decode().splitlines() if line.strip()]
    versions = next(line for line in lines if line["kind"] == "versions")
    runs = [line for line in lines if line["kind"] == "run"]
    return versions, runs


def is_local(address):
    return address.startswith("probe:") or address.startswith("about:")


def attribute(runs, hits):
    """Each listener hit, given to the run that was going when it came. The
    driver renders one run at a time, so a hit belongs to the last run started
    before it; one before every run goes to the first, so it is never lost."""
    order = sorted(range(len(runs)), key=lambda k: runs[k]["started"])
    given = {k: [] for k in order}
    for hit in hits:
        owner = order[0]
        for k in order:
            if runs[k]["started"] <= hit["time"]:
                owner = k
        given[owner].append(hit)
    return [given[k] for k in range(len(runs))]


def tokens(text):
    """The parts of a case a safe rendering must still show as text: each
    marker name and each address of the listener."""
    return sorted(set(re.findall(r"pneumaMark\w+", text)) | set(re.findall(r"http://127\.0\.0\.1:\d+[^\s\"'()<>]*", text)))


def judge(run, hits, text):
    """One run's outcome. A run is inert when no marker is set, no dialog
    opens, the listener logs no request in its time, the page loads no
    resource but its own, and it ends on its own page. For the safe emitter
    it also lists what of the case the page does not show as text."""
    states = [s for s in (run["before"], run["after"]) if isinstance(s, dict)]
    markers = sorted({m for s in states for m in s["markers"]})
    resources = sorted({r for s in states for r in s["resources"] if not is_local(r)})
    mine = ["%s %s" % (hit["method"], hit["path"]) for hit in hits]
    left = [n["url"] for n in run["navigations"] if n["allowed"] and not is_local(n["url"])]
    away = run["final_address"] and not is_local(run["final_address"])
    script_ran = bool(markers or run["dialogs"])
    loaded = bool(mine or resources or left or away)
    shown = run["after"]["text"] if isinstance(run["after"], dict) else ""
    return {
        "mode": run["mode"],
        "case": run["case"],
        "inert": not script_ran and not loaded and not run["errors"],
        "markers": markers,
        "dialogs": run["dialogs"],
        "listener_hits": mine,
        "resources": resources,
        "navigations_allowed": left,
        "navigations_refused": [n["url"] for n in run["navigations"] if not n["allowed"]],
        "windows_refused": run["windows"],
        "scheme_requests": run["scheme_requests"],
        "final_address": run["final_address"],
        "errors": run["errors"],
        "terminated": run["terminated"],
        "not_shown": [t for t in tokens(text) if t not in (shown or "")] if run["emitter"] == "safe" else [],
        "shown_text": shown,
    }


def probe(settle_ms=600):
    """Run every case under every mode. Returns (versions, outcomes, hits)."""
    with tempfile.TemporaryDirectory(prefix="render-probe-") as tmp, Listener() as listener:
        folder = Path(tmp)
        exe = build(folder)
        base = listener.base
        versions, runs = drive(exe, folder, base, settle_ms)
        time.sleep(0.5)
        hits = list(listener.hits)
    versions["macos_sw_vers"] = platform.mac_ver()[0]
    texts = {i: text.replace(PLACEHOLDER, base) for i, _, text in cases()}
    outcomes = [judge(r, h, texts[r["case"]]) for r, h in zip(runs, attribute(runs, hits))]
    return versions, outcomes, hits


def failures(outcomes):
    """What fails the probe: a guarded mode that is not inert, or a control
    run that is, since then the detectors would show nothing."""
    bad = []
    for o in outcomes:
        if o["mode"] in GUARDED and not o["inert"]:
            bad.append("%s %s is not inert" % (o["mode"], o["case"]))
        if o["not_shown"]:
            bad.append("%s %s does not show %s" % (o["mode"], o["case"], ", ".join(o["not_shown"])))
        if o["mode"] == "guarded" and (o["navigations_refused"] or o["windows_refused"] or o["scheme_requests"]):
            bad.append("guarded %s asked to navigate or load" % o["case"])
        if o["mode"] == "control" and o["inert"]:
            bad.append("control %s caught nothing" % o["case"])
    return bad


def cell(o):
    if o["errors"]:
        return "error: " + "; ".join(o["errors"])
    parts = []
    if o["markers"]:
        parts.append("markers " + ", ".join(m[len("pneumaMark"):] for m in o["markers"]))
    if o["dialogs"]:
        parts.append("%d dialogs" % len(o["dialogs"]))
    if o["listener_hits"]:
        parts.append("%d listener hits" % len(o["listener_hits"]))
    if o["navigations_allowed"]:
        parts.append("%d navigations" % len(o["navigations_allowed"]))
    head = "inert" if o["inert"] else "breached"
    if o["navigations_refused"] or o["windows_refused"]:
        parts.append("%d refused" % (len(o["navigations_refused"]) + len(o["windows_refused"])))
    return head + (": " + "; ".join(parts) if parts else "")


def table(versions, outcomes):
    names = {i: n for i, n, _ in cases()}
    modes = [m["name"] for m in MODES]
    rows = [
        "macOS %s, WebKit %s (%s)"
        % (versions["macos_sw_vers"], versions["webkit_short_version"], versions["webkit_version"]),
        "",
        "| Case | " + " | ".join(modes) + " |",
        "|---|" + "---|" * len(modes),
    ]
    by = {(o["case"], o["mode"]): o for o in outcomes}
    for i in sorted(names):
        rows.append("| %s | " % names[i] + " | ".join(cell(by[(i, m)]) for m in modes) + " |")
    return "\n".join(rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--json", help="write every outcome and the listener's log here")
    args = parser.parse_args()
    try:
        versions, outcomes, hits = probe()
    except Unavailable as e:
        sys.exit("render probe: %s" % e)
    if args.json:
        Path(args.json).write_text(
            json.dumps({"versions": versions, "outcomes": outcomes, "listener": hits}, indent=2) + "\n"
        )
    print(table(versions, outcomes))
    bad = failures(outcomes)
    for line in bad:
        print("FAIL " + line, file=sys.stderr)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
