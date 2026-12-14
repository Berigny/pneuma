#!/usr/bin/env python3
"""The F6.4 comparison of the two candidate similarity models of design 12,
item 3, on synthetic text only (docs/spikes/similarity-models.md).

    compare.py names
    compare.py fetch --files DIR --out DIR [--model NAME] [--base URL]
    compare.py run --model NAME --run K --files DIR --out DIR
                   [--entries N] [--queries N] [--seed N] [--backend B]
    compare.py same RUN_A RUN_B
    compare.py summary --out DIR [--model NAME ...]

`names` prints the names in models.toml, one a line. `fetch` fetches each
model's files into DIR/NAME/ and writes OUT/fetch-NAME.json: each file's
path, size, sha256 and the repository commit it came from, or why the files
could not be fetched. `run` builds an index of N synthetic entries through
the model, times it, times each query, and writes OUT/run-NAME-K.json with
the lists each query gave. `same` says whether two runs gave identical
lists. `summary` compares the two runs of each model and prints a Markdown
table, and writes OUT/summary.json.

Every number this writes is a decimal string. Times are whole milliseconds
for a build and whole microseconds for a query; sizes are bytes.

The model `stub` needs no file and no package: a hashed count of words, for
the harness's own tests. The two candidates need numpy, onnxruntime and
tokenizers (requirements.txt), which only the similarity-models workflow
installs. The search compares the query with every entry, as pneuma-similar
does, scores each pair in whole hundredths rounded down from the 32-bit
cosine (docs/contracts/similar.md, section 6.2), and orders by hundredths,
then by entry id. It keeps design 7's limit of 5 at a floor of 0: the floor
and its step stay open.

This is a spike: it is outside the workspace and outside CI, and nothing in
pneuma reads it.
"""

import argparse
import hashlib
import json
import math
import os
import platform
import re
import struct
import sys
import time
import tomllib
import urllib.error
import urllib.request
from array import array
from pathlib import Path

HERE = Path(__file__).resolve().parent
MODELS = HERE / "models.toml"
FORMAT = "pneuma-similarity-spike/0"
STUB = "stub"
BASE = "https://huggingface.co"
AGENT = "pneuma-similarity-spike/0"

# Design 7's limit on inferred[]; the floor is open (foundation 11), so the
# lists are kept at a floor of 0.
LIMIT = 5
FLOOR = 0
ENTRIES = "50000"
QUERIES = "200"
SEED = "193"
MAX_ENTRIES = 1_000_000
MAX_QUERIES = 100_000
BATCH = 64
DECIMAL = re.compile(r"0|[1-9][0-9]*")
ROLES = {"model": "model.onnx", "tokenizer": "tokenizer.json"}
TIMEOUT = 120
CHUNK = 1 << 20


class SpikeError(Exception):
    """A usage error or a file this harness refuses: exit 2."""


def decimal(value, where, low, high):
    """A decimal string from `low` to `high`, as an int."""
    if not isinstance(value, str) or not DECIMAL.fullmatch(value):
        raise SpikeError(f"{where} is not a decimal string: {value!r}")
    n = int(value)
    if not low <= n <= high:
        raise SpikeError(f"{where} is not from {low} to {high}: {value}")
    return n


def models(path=MODELS):
    """The candidates of models.toml, by name, in file order."""
    doc = tomllib.loads(path.read_text(encoding="utf-8"))
    out = {}
    for spec in doc.get("model", []):
        name = spec["name"]
        if name in out or name == STUB or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9.-]*", name):
            raise SpikeError(f"models.toml: a bad or repeated name: {name!r}")
        decimal(spec["dimensions"], f"{name}: dimensions", 1, 65536)
        decimal(spec["max_tokens"], f"{name}: max_tokens", 1, 65536)
        roles = [f["role"] for f in spec["file"]]
        if sorted(roles) != sorted(ROLES):
            raise SpikeError(f"models.toml: {name} must list one file for each of {sorted(ROLES)}")
        out[name] = spec
    return out


# --- Synthetic text -----------------------------------------------------------

# xorshift64*, as pneuma-synth's pseudo-word generator (tools/ref/synth.py):
# state x, then x ^= x >> 12, x ^= x << 25, x ^= x >> 27, and the output is
# x times 0x2545F4914F6CDD1D, all mod 2^64.
MULTIPLIER = 0x2545F4914F6CDD1D
MASK = (1 << 64) - 1
SYLLABLES = tuple(c + v for c in "gklmnrvz" for v in "aiou")

# Plain sentences in four languages, with nouns to fill them. Every text is
# made here from a seed: no person wrote any of it.
NOUNS = {
    "en": ("train", "bicycle", "kitchen", "garden", "harbour", "library", "printer", "laptop", "river", "bridge",
           "market", "bakery", "concert", "museum", "station", "tunnel", "meeting", "invoice", "recipe", "kettle",
           "window", "ladder", "forecast", "timetable"),
    "fr": ("train", "vélo", "cuisine", "jardin", "port", "bibliothèque", "imprimante", "ordinateur", "rivière",
           "pont", "marché", "boulangerie", "concert", "musée", "gare", "tunnel", "réunion", "facture", "recette",
           "bouilloire", "fenêtre", "échelle", "météo", "horaire"),
    "de": ("Zug", "Fahrrad", "Küche", "Garten", "Hafen", "Bibliothek", "Drucker", "Laptop", "Fluss", "Brücke",
           "Markt", "Bäckerei", "Konzert", "Museum", "Bahnhof", "Tunnel", "Besprechung", "Rechnung", "Rezept",
           "Wasserkocher", "Fenster", "Leiter", "Wetterbericht", "Fahrplan"),
    "es": ("tren", "bicicleta", "cocina", "jardín", "puerto", "biblioteca", "impresora", "portátil", "río",
           "puente", "mercado", "panadería", "concierto", "museo", "estación", "túnel", "reunión", "factura",
           "receta", "hervidor", "ventana", "escalera", "pronóstico", "horario"),
}
FRAMES = {
    "en": ("The {a} near the {b} was closed for {n} days.",
           "We moved the {a} to the {b} after {n} minutes.",
           "Ask {w} whether the {a} still needs the {b}.",
           "The {a} costs {n} euros more than the {b}.",
           "Nobody checked the {a} before the {b} opened.",
           "The note about the {a} lists {n} steps for the {b}."),
    "fr": ("Le {a} près du {b} est fermé depuis {n} jours.",
           "Nous avons déplacé le {a} vers le {b} après {n} minutes.",
           "Demande à {w} si le {a} a encore besoin du {b}.",
           "Le {a} coûte {n} euros de plus que le {b}.",
           "Personne n'a vérifié le {a} avant l'ouverture du {b}."),
    "de": ("Der {a} neben dem {b} war {n} Tage geschlossen.",
           "Wir haben den {a} nach {n} Minuten zum {b} gebracht.",
           "Frag {w}, ob der {a} den {b} noch braucht.",
           "Der {a} kostet {n} Euro mehr als der {b}.",
           "Niemand hat den {a} geprüft, bevor der {b} öffnete."),
    "es": ("El {a} junto al {b} estuvo cerrado {n} días.",
           "Movimos el {a} al {b} después de {n} minutos.",
           "Pregunta a {w} si el {a} todavía necesita el {b}.",
           "El {a} cuesta {n} euros más que el {b}.",
           "Nadie revisó el {a} antes de que abriera el {b}."),
}
LANGUAGES = ("en", "fr", "de", "es")
MAX_SENTENCES = 4


class Rng:
    def __init__(self, seed):
        if not 0 < seed <= MASK:
            raise SpikeError("a seed is 1 to 2^64 - 1")
        self.x = seed

    def next(self):
        x = self.x
        x ^= x >> 12
        x ^= (x << 25) & MASK
        x ^= x >> 27
        self.x = x
        return (x * MULTIPLIER) & MASK

    def below(self, n):
        """The next output's top 32 bits, mod n."""
        return (self.next() >> 32) % n

    def word(self):
        n = 2 + self.below(3)
        return "".join(SYLLABLES[self.next() >> 59] for _ in range(n)).capitalize()


def sentence(rng, language):
    frames, nouns = FRAMES[language], NOUNS[language]
    return frames[rng.below(len(frames))].format(
        a=nouns[rng.below(len(nouns))], b=nouns[rng.below(len(nouns))], n=1 + rng.below(90), w=rng.word()
    )


def texts(seed, entries, queries):
    """(entry texts, query texts): each entry is one to four sentences in one
    language, each query one sentence, all from one generator."""
    rng = Rng(seed)
    out = []
    for _ in range(entries):
        language = LANGUAGES[rng.below(len(LANGUAGES))]
        out.append(" ".join(sentence(rng, language) for _ in range(1 + rng.below(MAX_SENTENCES))))
    asked = [sentence(rng, LANGUAGES[rng.below(len(LANGUAGES))]) for _ in range(queries)]
    return out, asked


def entry_id(i):
    """The id of entry i, from 0: fixed width, so byte order is index order."""
    return f"e{i + 1:07d}"


# --- Scores and lists -----------------------------------------------------------


def f32(x):
    """x rounded to a 32-bit float, as a Python float."""
    try:
        return struct.unpack("<f", struct.pack("<f", x))[0]
    except OverflowError:
        return math.copysign(math.inf, x)


def hundredths(score):
    """A score as whole hundredths, as pneuma-similar's float adapter gives
    them: the largest whole h at most 100 times the score as a 32-bit float
    computes it, so 1 or more gives 100, and below 0 or not a number 0."""
    s = f32(score)
    if s != s:
        return 0
    # Two 32-bit floats multiply exactly in 64 bits; rounding the product to
    # 32 bits gives the 32-bit product.
    p = f32(s * 100.0)
    if p >= 100:
        return 100
    if p <= 0:
        return 0
    return math.floor(p)


def select(h, floor, limit):
    """The indices of the first `limit` entries at `floor` or more, by
    hundredths descending, then by index: the pure form."""
    import heapq

    return [i for _, i in heapq.nsmallest(limit, ((-v, i) for i, v in enumerate(h) if v >= floor))]


def order_bytes(order, h):
    """The full order as bytes: each index as four bytes little-endian, then
    its hundredths as one byte."""
    out = bytearray()
    for i in order:
        out += struct.pack("<IB", i, h[i])
    return bytes(out)


def full_order(h):
    return sorted(range(len(h)), key=lambda i: (-h[i], i))


class Pure:
    """Rows as 32-bit floats in Python: the stub's search where numpy is
    not installed."""

    name = "pure"

    def matrix(self, rows):
        return [array("f", r) for r in rows]

    def row_bytes(self, matrix):
        out = bytearray()
        for r in matrix:
            r = array("f", r)
            if sys.byteorder != "little":
                r.byteswap()
            out += r.tobytes()
        return bytes(out)

    def hundredths(self, matrix, q):
        q = array("f", q)
        return [hundredths(sum(a * b for a, b in zip(r, q))) for r in matrix]

    def select(self, h, floor, limit):
        return select(h, floor, limit)

    def full(self, h):
        return order_bytes(full_order(h), h)


class Numpy:
    """Rows as one 32-bit float matrix: the search of every real run."""

    name = "numpy"

    def __init__(self):
        import numpy

        self.np = numpy

    def matrix(self, rows):
        return self.np.ascontiguousarray(self.np.asarray(rows, dtype=self.np.float32))

    def row_bytes(self, matrix):
        return matrix.astype("<f4").tobytes()

    def hundredths(self, matrix, q):
        np = self.np
        scores = matrix @ np.asarray(q, dtype=np.float32)
        p = np.floor(scores * np.float32(100))
        p = np.nan_to_num(p, nan=0.0, posinf=100.0, neginf=0.0)
        return np.clip(p, 0, 100).astype(np.int64)

    def select(self, h, floor, limit):
        np = self.np
        n = len(h)
        if limit <= 0 or n == 0:
            return []
        if limit < n:
            kth = np.partition(h, n - limit)[n - limit]
            candidates = np.nonzero(h >= max(kth, floor))[0]
        else:
            candidates = np.nonzero(h >= floor)[0]
        # Candidates come in index order, and a stable sort keeps it among
        # equal hundredths.
        ranked = candidates[np.argsort(-h[candidates], kind="stable")]
        return [int(i) for i in ranked[:limit]]

    def full(self, h):
        np = self.np
        order = np.lexsort((np.arange(len(h)), -h))
        out = np.empty(len(h), dtype=[("i", "<u4"), ("h", "u1")])
        out["i"] = order
        out["h"] = h[order]
        return out.tobytes()


def backend(name):
    if name == "pure":
        return Pure()
    if name == "numpy":
        return Numpy()
    try:
        return Numpy()
    except ImportError:
        return Pure()


# --- Models -----------------------------------------------------------------------


class Stub:
    """A hashed count of words in `dims` places: no file, no package. Only
    the harness's own tests use it; it says nothing about either model."""

    LABEL = b"pneuma-similarity-stub/0"

    def __init__(self, dims=64):
        self.dims = dims
        self.version = f"pneuma-similarity-stub/0 dims={dims}"

    def vector(self, text):
        v = [0.0] * self.dims
        for w in re.findall(r"\w+", text.lower()):
            d = hashlib.sha256(self.LABEL + b"\0" + w.encode("utf-8")).digest()
            v[int.from_bytes(d, "big") % self.dims] += 1.0
        norm = math.sqrt(sum(x * x for x in v)) or 1.0
        return [x / norm for x in v]

    def embed(self, items, kind):
        return [self.vector(t) for t in items]


class Onnx:
    """A candidate model through ONNX Runtime: its tokenizer, the model's
    last hidden state averaged over the text's tokens, then scaled to
    length 1, as the models' cards describe."""

    def __init__(self, spec, folder, fetched):
        import numpy
        import onnxruntime
        from tokenizers import Tokenizer

        self.np = numpy
        self.dims = int(spec["dimensions"])
        self.prefix = {"entry": spec["entry_prefix"], "query": spec["query_prefix"]}
        self.tok = Tokenizer.from_file(str(folder / ROLES["tokenizer"]))
        self.tok.no_padding()
        self.tok.enable_truncation(max_length=int(spec["max_tokens"]))
        pad = self.tok.token_to_id("<pad>")
        self.pad = 0 if pad is None else pad
        self.session = onnxruntime.InferenceSession(str(folder / ROLES["model"]), providers=["CPUExecutionProvider"])
        self.inputs = [i.name for i in self.session.get_inputs()]
        outputs = [o.name for o in self.session.get_outputs()]
        self.output = next((n for n in ("sentence_embedding", "last_hidden_state") if n in outputs), outputs[0])
        files = {f["role"]: f for f in fetched["files"]}
        self.version = (
            f"{spec['name']} commit={files['model'].get('commit', '')} "
            f"model-sha256={files['model']['sha256']} tokenizer-sha256={files['tokenizer']['sha256']} "
            f"onnxruntime={onnxruntime.__version__} max-tokens={spec['max_tokens']} output={self.output}"
        )

    def embed(self, items, kind):
        np = self.np
        prefix = self.prefix[kind]
        encodings = self.tok.encode_batch([prefix + t for t in items])
        # Batches of texts of like length, in a fixed order, so padding is
        # small and every run batches alike.
        order = sorted(range(len(encodings)), key=lambda i: (len(encodings[i].ids), i))
        out = np.empty((len(items), self.dims), dtype=np.float32)
        for start in range(0, len(order), BATCH):
            part = order[start : start + BATCH]
            width = max(len(encodings[i].ids) for i in part)
            ids = np.full((len(part), width), self.pad, dtype=np.int64)
            mask = np.zeros((len(part), width), dtype=np.int64)
            for r, i in enumerate(part):
                n = len(encodings[i].ids)
                ids[r, :n] = encodings[i].ids
                mask[r, :n] = 1
            feed = {}
            for name in self.inputs:
                if name == "input_ids":
                    feed[name] = ids
                elif name == "attention_mask":
                    feed[name] = mask
                elif name == "token_type_ids":
                    feed[name] = np.zeros_like(ids)
                else:
                    raise SpikeError(f"the model asks for an input this harness does not give: {name}")
            result = self.session.run([self.output], feed)[0]
            if result.ndim == 3:
                weights = mask[:, :, None].astype(np.float32)
                pooled = (result * weights).sum(axis=1) / np.maximum(weights.sum(axis=1), np.float32(1))
            else:
                pooled = result
            if pooled.shape[1] != self.dims:
                raise SpikeError(f"the model gives {pooled.shape[1]} numbers an entry, not {self.dims}")
            norms = np.linalg.norm(pooled, axis=1, keepdims=True)
            out[part] = pooled / np.maximum(norms, np.float32(1e-12))
        return out


# --- Fetching ---------------------------------------------------------------------


class _NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def _headers(url):
    """The repository's own headers for a file: its commit and its etag,
    which a redirect to the file's store would drop. {} for a file URL."""
    if not url.startswith(("http://", "https://")):
        return {}
    opener = urllib.request.build_opener(_NoRedirect)
    request = urllib.request.Request(url, method="HEAD", headers={"User-Agent": AGENT})
    try:
        with opener.open(request, timeout=TIMEOUT) as r:
            h = r.headers
    except urllib.error.HTTPError as err:
        if err.code not in (301, 302, 303, 307, 308):
            raise
        h = err.headers
    out = {}
    for key, name in (("commit", "X-Repo-Commit"), ("etag", "X-Linked-Etag"), ("etag", "ETag"),
                      ("size", "X-Linked-Size")):
        if key not in out and h.get(name):
            out[key] = h.get(name).strip('"')
    return out


def _download(url, dest):
    """(bytes, sha256) of the file at url, written to dest."""
    digest = hashlib.sha256()
    size = 0
    request = urllib.request.Request(url, headers={"User-Agent": AGENT})
    with urllib.request.urlopen(request, timeout=TIMEOUT) as r, open(dest, "wb") as f:
        while True:
            chunk = r.read(CHUNK)
            if not chunk:
                break
            digest.update(chunk)
            size += len(chunk)
            f.write(chunk)
    return size, digest.hexdigest()


def fetch_model(spec, files_dir, base=BASE):
    """The fetch record of one model: each file fetched, or why not."""
    folder = files_dir / spec["name"]
    folder.mkdir(parents=True, exist_ok=True)
    record = {"format": FORMAT, "model": spec["name"], "repository": spec["repository"],
              "revision": spec["revision"], "files": [], "tried": []}
    for f in spec["file"]:
        dest = folder / ROLES[f["role"]]
        for path in f["paths"]:
            url = f"{base}/{spec['repository']}/resolve/{spec['revision']}/{path}"
            try:
                seen = _headers(url)
                size, sha = _download(url, dest)
            except (urllib.error.URLError, OSError, ValueError) as err:
                record["tried"].append({"path": path, "why": _why(err)})
                continue
            pinned = f.get("sha256")
            if pinned and pinned != sha:
                record["tried"].append({"path": path, "why": f"sha256 {sha}, not the pinned {pinned}"})
                continue
            got = {"role": f["role"], "path": path, "url": url, "bytes": str(size), "sha256": sha,
                   "pinned": "yes" if pinned else "no"}
            got.update(seen)
            record["files"].append(got)
            break
        else:
            record["status"] = "unfetched"
            record["why"] = f"no path of the {f['role']} file was served: " + "; ".join(
                f"{t['path']}: {t['why']}" for t in record["tried"])
            return record
    record["status"] = "fetched"
    return record


def _why(err):
    text = f"{type(err).__name__}: {err}"
    return text[:300]


# --- A run ------------------------------------------------------------------------


def _machine(search):
    from importlib import metadata

    cpu = ""
    try:
        for line in Path("/proc/cpuinfo").read_text(encoding="utf-8").splitlines():
            if line.startswith("model name"):
                cpu = line.split(":", 1)[1].strip()
                break
    except OSError:
        cpu = platform.processor()
    packages = {}
    for name in ("numpy", "onnxruntime", "tokenizers"):
        try:
            packages[name] = metadata.version(name)
        except metadata.PackageNotFoundError:
            pass
    return {"platform": platform.platform(), "machine": platform.machine(), "cpu": cpu,
            "cpus": str(os.cpu_count() or 0), "python": platform.python_version(), "packages": packages,
            "search": search.name}


def _runtime_files():
    """The native libraries the two models' runtime adds: ONNX Runtime's and
    the tokenizer's, as this Python build installs them."""
    out = []
    for package in ("onnxruntime", "tokenizers"):
        try:
            module = __import__(package)
        except ImportError:
            continue
        root = Path(module.__file__).resolve().parent
        for p in sorted(root.rglob("*")):
            if p.is_file() and (p.suffix in (".so", ".dylib", ".pyd") or ".so." in p.name):
                out.append({"path": f"{package}/{p.relative_to(root).as_posix()}", "bytes": str(p.stat().st_size)})
    return out


def _median_p95(values):
    s = sorted(values)
    if not s:
        return "0", "0"
    median = s[(len(s) - 1) // 2]
    # Nearest rank: the smallest value at or above 95% of them.
    p95 = s[max(0, -(-95 * len(s) // 100) - 1)]
    return str(median), str(p95)


def run(name, k, files_dir, out_dir, entries, queries, seed, search, spec=None):
    """One run of one model: the run record."""
    record = {"format": FORMAT, "model": name, "run": str(k), "entries": str(entries), "queries": str(queries),
              "seed": str(seed), "limit": str(LIMIT), "floor": str(FLOOR), "machine": _machine(search)}
    fetched = None
    if name != STUB:
        fetch_path = out_dir / f"fetch-{name}.json"
        if not fetch_path.is_file():
            record.update(status="unfetched", why="no fetch record: the fetch step did not run for this model")
            return record
        fetched = json.loads(fetch_path.read_text(encoding="utf-8"))
        if fetched.get("status") != "fetched":
            record.update(status="unfetched", why=fetched.get("why", "the files were not fetched"))
            return record
    entry_texts, query_texts = texts(seed, entries, queries)
    try:
        t0 = time.perf_counter_ns()
        model = Stub() if name == STUB else Onnx(spec, files_dir / name, fetched)
        t1 = time.perf_counter_ns()
        rows = search.matrix(model.embed(entry_texts, "entry"))
        t2 = time.perf_counter_ns()
        raw = search.row_bytes(rows)
        index = files_dir / f"index-{name}-{k}.f32"
        index.parent.mkdir(parents=True, exist_ok=True)
        with open(index, "wb") as f:
            f.write(raw)
            f.flush()
            os.fsync(f.fileno())
        t3 = time.perf_counter_ns()
        timed, embeds, searches, lists = [], [], [], []
        for qi, text in enumerate(query_texts):
            a = time.perf_counter_ns()
            q = model.embed([text], "query")[0]
            b = time.perf_counter_ns()
            h = search.hundredths(rows, q)
            hits = search.select(h, FLOOR, LIMIT)
            c = time.perf_counter_ns()
            timed.append((c - a) // 1000)
            embeds.append((b - a) // 1000)
            searches.append((c - b) // 1000)
            lists.append({"query": f"q{qi + 1:05d}",
                          "hits": [{"id": entry_id(i), "hundredths": str(int(h[i]))} for i in hits],
                          "full_sha256": hashlib.sha256(search.full(h)).hexdigest()})
    except Exception as err:  # a model that cannot run is a finding, not a crash
        record.update(status="failed", why=_why(err))
        return record
    model_files = fetched["files"] if fetched else []
    runtime = _runtime_files() if fetched else []
    model_bytes = sum(int(f["bytes"]) for f in model_files)
    runtime_bytes = sum(int(f["bytes"]) for f in runtime)
    record.update(
        status="ran",
        model_version=model.version,
        dimensions=str(model.dims),
        build={"load_ms": str((t1 - t0) // 1_000_000), "embed_ms": str((t2 - t1) // 1_000_000),
               "write_ms": str((t3 - t2) // 1_000_000), "total_ms": str((t3 - t0) // 1_000_000)},
        query=dict(zip(("median_us", "p95_us"), _median_p95(timed)))
        | dict(zip(("embed_median_us", "embed_p95_us"), _median_p95(embeds)))
        | dict(zip(("search_median_us", "search_p95_us"), _median_p95(searches))),
        size={"model_bytes": str(model_bytes), "index_bytes": str(len(raw)), "runtime_bytes": str(runtime_bytes),
              "added_bytes": str(model_bytes + len(raw) + runtime_bytes),
              "model_files": [{"role": f["role"], "path": f["path"], "bytes": f["bytes"]} for f in model_files],
              "runtime_files": runtime},
        vectors_sha256=hashlib.sha256(raw).hexdigest(),
        lists=lists,
        lists_sha256=hashlib.sha256(json.dumps(lists, sort_keys=True).encode()).hexdigest(),
    )
    return record


def same(a, b):
    """Whether two run records gave identical lists, and where they first
    differ."""
    out = {"model": a.get("model"), "runs": [a.get("run"), b.get("run")]}
    if a.get("status") != "ran" or b.get("status") != "ran":
        out.update(identical_lists="not compared", why="both runs must have run")
        return out
    for key in ("model", "model_version", "entries", "queries", "seed", "limit", "floor"):
        if a.get(key) != b.get(key):
            out.update(identical_lists="not compared", why=f"the runs differ in {key}")
            return out
    out["identical_vectors"] = "yes" if a["vectors_sha256"] == b["vectors_sha256"] else "no"
    for x, y in zip(a["lists"], b["lists"]):
        if x["hits"] != y["hits"]:
            out.update(identical_lists="no", first_difference=f"{x['query']}: the first {LIMIT} hits")
            return out
        if x["full_sha256"] != y["full_sha256"]:
            out.update(identical_lists="no", first_difference=f"{x['query']}: the full order")
            return out
    if len(a["lists"]) != len(b["lists"]):
        out.update(identical_lists="no", first_difference="the number of lists")
        return out
    out["identical_lists"] = "yes"
    return out


# --- The summary --------------------------------------------------------------------


def _seconds(ms):
    ms = int(ms)
    return f"{ms // 1000}.{ms % 1000:03d} s"


def _millis(us):
    us = int(us)
    return f"{us // 1000}.{us % 1000:03d} ms"


def _megabytes(n):
    n = int(n)
    return f"{n // 1_000_000}.{n % 1_000_000 // 100_000} MB"


def _read(path):
    return json.loads(path.read_text(encoding="utf-8")) if path.is_file() else None


def summary(out_dir, names):
    rows, lines = [], [
        "| Model | Files | Build, run 1 / run 2 | Query median / p95, run 1 | Query median / p95, run 2 | Added size "
        "(model + index + runtime) | Identical lists | Identical vectors |",
        "|---|---|---|---|---|---|---|---|",
    ]
    for name in names:
        fetched = _read(out_dir / f"fetch-{name}.json")
        runs = [_read(out_dir / f"run-{name}-{k}.json") for k in (1, 2)]
        row = {"model": name, "fetch": fetched, "runs": runs}
        if name != STUB and (fetched is None or fetched.get("status") != "fetched"):
            why = "no fetch record" if fetched is None else fetched.get("why", "")
            row["result"] = "unfetched"
            lines.append(f"| {name} | not fetched: {why} | | | | | | |")
            rows.append(row)
            continue
        if any(r is None or r.get("status") != "ran" for r in runs):
            whys = "; ".join("no run" if r is None else f"run {r['run']}: {r['status']} {r.get('why', '')}"
                             for r in runs)
            row["result"] = "incomplete"
            lines.append(f"| {name} | fetched | {whys} | | | | | |")
            rows.append(row)
            continue
        compared = same(*runs)
        row["same"] = compared
        row["result"] = "ran"
        a, b = runs
        s = a["size"]
        files = ", ".join(f"{f['path']} {_megabytes(f['bytes'])}" for f in s["model_files"]) or "none"
        lines.append(
            f"| {name} | {files} | {_seconds(a['build']['total_ms'])} / {_seconds(b['build']['total_ms'])} | "
            f"{_millis(a['query']['median_us'])} / {_millis(a['query']['p95_us'])} | "
            f"{_millis(b['query']['median_us'])} / {_millis(b['query']['p95_us'])} | "
            f"{_megabytes(s['added_bytes'])} ({_megabytes(s['model_bytes'])} + {_megabytes(s['index_bytes'])} + "
            f"{_megabytes(s['runtime_bytes'])}) | {compared['identical_lists']} | "
            f"{compared.get('identical_vectors', '')} |"
        )
        rows.append(row)
    record = {"format": FORMAT, "models": rows}
    (out_dir / "summary.json").write_text(json.dumps(record, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    return "\n".join(lines) + "\n"


# --- The command line ---------------------------------------------------------------


def _write(path, record):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(record, indent=1, sort_keys=True) + "\n", encoding="utf-8")


def main(argv, out=sys.stdout, err=sys.stderr):
    parser = argparse.ArgumentParser(prog="compare.py", description=__doc__.split("\n\n")[0])
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("names")
    p = commands.add_parser("fetch")
    p.add_argument("--files", required=True, type=Path)
    p.add_argument("--out", required=True, type=Path)
    p.add_argument("--model", action="append")
    p.add_argument("--base", default=BASE)
    p = commands.add_parser("run")
    p.add_argument("--model", required=True)
    p.add_argument("--run", required=True)
    p.add_argument("--files", required=True, type=Path)
    p.add_argument("--out", required=True, type=Path)
    p.add_argument("--entries", default=ENTRIES)
    p.add_argument("--queries", default=QUERIES)
    p.add_argument("--seed", default=SEED)
    p.add_argument("--backend", choices=("auto", "pure", "numpy"), default="auto")
    p = commands.add_parser("same")
    p.add_argument("first", type=Path)
    p.add_argument("second", type=Path)
    p = commands.add_parser("summary")
    p.add_argument("--out", required=True, type=Path)
    p.add_argument("--model", action="append")
    args = parser.parse_args(argv)
    try:
        known = models()
        if args.command == "names":
            print("\n".join(known), file=out)
            return 0
        if args.command == "fetch":
            for name in args.model or list(known):
                if name not in known:
                    raise SpikeError(f"no model {name} in models.toml")
                record = fetch_model(known[name], args.files, args.base)
                _write(args.out / f"fetch-{name}.json", record)
                print(f"{name}: {record['status']} {record.get('why', '')}".rstrip(), file=out)
                # The hashes go in the job's log too: the design pins none.
                for f in record["files"]:
                    print(f"  {f['role']} {f['path']}: {f['bytes']} bytes, sha256 {f['sha256']}, "
                          f"commit {f.get('commit', 'not given')}, pinned {f['pinned']}", file=out)
            return 0
        if args.command == "run":
            if args.model != STUB and args.model not in known:
                raise SpikeError(f"no model {args.model} in models.toml")
            k = decimal(args.run, "--run", 1, 9)
            entries = decimal(args.entries, "--entries", 1, MAX_ENTRIES)
            queries = decimal(args.queries, "--queries", 1, MAX_QUERIES)
            seed = decimal(args.seed, "--seed", 1, MASK)
            record = run(args.model, k, args.files, args.out, entries, queries, seed, backend(args.backend),
                         known.get(args.model))
            _write(args.out / f"run-{args.model}-{k}.json", record)
            print(f"{args.model} run {k}: {record['status']} {record.get('why', '')}".rstrip(), file=out)
            return 0
        if args.command == "same":
            print(json.dumps(same(_read(args.first) or {}, _read(args.second) or {}), sort_keys=True), file=out)
            return 0
        print(summary(args.out, args.model or list(known)), file=out, end="")
        return 0
    except SpikeError as e:
        print(f"compare.py: {e}", file=err)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
