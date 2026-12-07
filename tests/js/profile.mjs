// Foundation step F2.3 (docs/contracts/profile.md, section 12): every
// profile vector through CER's JavaScript reference, from a CER checkout at
// the commit Cargo.toml pins. Python wrote the vectors and the crate's tests
// read them; here CER's second implementation computes each value again.
//
// - objects.json: CER's checkObject (tools/reference/log.mjs) accepts every
//   sealed object, objectId (evidence.mjs:154) gives its id, and seal
//   (:159) of the object without its id gives that id and the same
//   canonical text; laneOf gives its lane, CER's digest of O7's inline rule
//   set its hash, and CER's sha256 of each schema file's bytes O10's hash
//   and every object's schema.hash.
// - bad.json: every refused object, which the vectors hold unsealed, passes
//   CER's own check once CER's seal gives it an id, so the profile check
//   alone refuses it (reading 15).
// - at.json: every deterministic at is formatMillis (log.mjs:190) of
//   serviceAt (:185) of the read time and the prev times.
// - periods.json: parseTimestamp's seconds and nanoseconds, and the period
//   and day by floor division in BigInt.
// - lanes.json: laneOf.
// - idem.json: each message built again from its parts, and each key an
//   HMAC-SHA256 through node:crypto, or the refusal's code. CER has no part
//   in the key, so this is a third implementation, not a check against CER.
//
//   node tests/js/profile.mjs --cer DIR             checks the committed
//                                                   vectors with CER's
//                                                   JavaScript in DIR
//   node tests/js/profile.mjs --cer DIR --vectors V checks the six files in
//                                                   V instead, which must
//                                                   hold nothing else; a
//                                                   test plants faults there
//   node tests/js/profile.mjs --cer DIR --rust OUT  also checks the ids and
//                                                   ats a Rust test wrote to
//                                                   OUT/rust.json, and writes
//                                                   CER's to OUT/node.json
//   node tests/js/profile.mjs --pin                 prints CER's repository
//                                                   and the pinned commit
//
// DIR must be a git checkout whose HEAD is the pinned commit and whose
// tracked files are unchanged; the script fails otherwise. It only reads DIR.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHmac } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const schemas = join(root, "schemas", "pneuma");
const files = ["at.json", "bad.json", "idem.json", "lanes.json", "objects.json", "periods.json"];
const readJson = (path) => JSON.parse(readFileSync(path, "utf8"));

function cases(file) {
  const envelope = readJson(join(vectors, file));
  assert.equal(envelope.contract, "profile", file);
  assert.ok(envelope.cases.length > 0, `${file}: no cases`);
  return envelope.cases;
}

// CER's repository and commit, as every evidence crate in Cargo.toml names
// them: one git address and one rev for all.
function pinned() {
  const manifest = readFileSync(join(root, "Cargo.toml"), "utf8");
  const deps = [...manifest.matchAll(/^evidence-[a-z]+ = \{ git = "([^"]+)", rev = "([0-9a-f]{40})" \}$/gm)];
  assert.ok(deps.length > 0, "Cargo.toml pins no evidence crate by rev");
  const [, git, rev] = deps[0];
  for (const [line, g, r] of deps) {
    assert.ok(g === git && r === rev, `Cargo.toml pins the evidence crates to more than one source: ${line}`);
  }
  return { git, rev };
}

function parseArgs(argv) {
  const out = { cer: null, rust: null, vectors: null, pin: false };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--pin") out.pin = true;
    else if (arg === "--cer" || arg === "--rust" || arg === "--vectors") {
      assert.ok(argv[i + 1] !== undefined, `${arg} needs a directory`);
      out[arg.slice(2)] = resolve(argv[i + 1]);
      i += 1;
    } else assert.fail(`unknown argument ${arg}`);
  }
  if (out.pin) assert.ok(out.cer === null && out.rust === null && out.vectors === null, "--pin takes no other argument");
  else assert.ok(out.cer !== null, "--cer DIR names the CER checkout");
  return out;
}

const args = parseArgs(process.argv.slice(2));
const vectors = args.vectors ?? join(root, "spikes", "vectors", "profile");
const pin = pinned();
if (args.pin) {
  console.log(`${pin.git} ${pin.rev}`);
  process.exit(0);
}

// The checkout is at the pinned commit, with its tracked files as committed.
const git = (...a) => execFileSync("git", ["--no-optional-locks", "-C", args.cer, ...a], { encoding: "utf8" }).trim();
const head = git("rev-parse", "--verify", "HEAD^{commit}");
assert.equal(head, pin.rev, `CER at ${args.cer} is at ${head}, not the pinned ${pin.rev}`);
assert.equal(git("status", "--porcelain", "--untracked-files=no"), "", `CER at ${args.cer} has changed files`);

// Every file of the folder is one of the six this script checks.
assert.deepEqual(readdirSync(vectors).sort(), files, `the vectors folder ${vectors} holds other files`);

const reference = (file) => import(pathToFileURL(join(args.cer, "tools", "reference", file)).href);
const ev = await reference("evidence.mjs");
const log = await reference("log.mjs");
const counts = {};
const count = (what) => {
  counts[what] = (counts[what] ?? 0) + 1;
};

// The schema files' hashes through CER's sha256 of their bytes.
const schemaHash = new Map();
for (const file of readdirSync(schemas).sort()) {
  assert.match(file, /^[a-z-]+@1\.json$/, file);
  schemaHash.set(`pneuma/${file.slice(0, -".json".length)}`, ev.sha256(readFileSync(join(schemas, file))));
}

// An object, its id and canonical text, and its lane, as CER gives them.
function cerObject(text, label) {
  let obj;
  try {
    obj = log.checkObject(text);
  } catch (err) {
    assert.fail(`${label}: CER refuses the object: ${err.code ?? err}`);
  }
  const { id: _id, ...rest } = obj;
  const sealed = ev.seal(rest);
  assert.equal(ev.objectId(obj), obj.id, label);
  assert.equal(sealed.id, obj.id, label);
  return { obj, id: sealed.id, canonical: ev.canonicalize(sealed), lane: log.laneOf(obj) };
}

// 1. objects.json.
const sealedCases = [];
for (const c of cases("objects.json")) {
  if (c.expect.canonical === undefined) {
    // O10: each kind's schema hash and lane; every schema file is listed.
    const kinds = c.expect.kinds;
    assert.deepEqual(kinds.map((k) => k.schema_ref).sort(), [...schemaHash.keys()], c.name);
    for (const k of kinds) {
      assert.equal(k.schema_ref, `pneuma/${k.kind}@1`, c.name);
      assert.equal(k.schema_hash, schemaHash.get(k.schema_ref), `${c.name}: ${k.kind}`);
      const lane = log.laneOf({ op: "assert", schema: { ref: k.schema_ref }, ext: { "pneuma/0": {} } });
      assert.equal(lane, k.lane, `${c.name}: ${k.kind}`);
      count("schema hashes");
    }
    continue;
  }
  const got = cerObject(c.expect.canonical, c.name);
  assert.equal(got.id, c.expect.id, c.name);
  assert.equal(got.canonical, c.expect.canonical, c.name);
  assert.equal(got.lane, c.expect.lane, c.name);
  assert.equal(got.obj.schema.hash, schemaHash.get(got.obj.schema.ref), c.name);
  if (c.expect.hash !== undefined) {
    assert.equal(ev.digest(got.obj.content.inline), c.expect.hash, c.name);
    assert.equal(got.obj.content.hash, c.expect.hash, c.name);
  }
  sealedCases.push({ name: c.name, id: got.id, canonical: got.canonical });
  count("objects");
}

// 2. bad.json: CER accepts every refused object once sealed.
for (const c of cases("bad.json")) {
  const unsealed = ev.parseStrict(c.input.object);
  assert.equal(unsealed.id, undefined, `${c.name}: held unsealed`);
  cerObject(ev.canonicalize(ev.seal(unsealed)), c.name);
  count("refused objects");
}

// 3. at.json.
const time = (text, label) => {
  const t = log.parseTimestamp(text);
  assert.ok(t !== null, `${label}: CER does not parse ${text}`);
  return t;
};
const atCases = [];
for (const c of cases("at.json")) {
  const prevs = c.input.prevs.map((p) => time(p, c.name));
  const at = log.formatMillis(log.serviceAt(time(c.input.read, c.name), prevs));
  assert.equal(at, c.expect.at, c.name);
  atCases.push({ name: c.name, at });
  count("ats");
}

// 4. periods.json: a period is 345,600 s and a day 86,400 s, floor division.
const floorDiv = (a, b) => {
  const q = a / b;
  return a % b !== 0n && (a < 0n) !== (b < 0n) ? q - 1n : q;
};
for (const c of cases("periods.json")) {
  const t = time(c.input.at, c.name);
  const secs = BigInt(t.secs);
  assert.equal(secs.toString(), c.expect.secs, c.name);
  assert.equal(String(t.nanos), c.expect.nanos, c.name);
  assert.equal(floorDiv(secs, 345_600n).toString(), c.expect.period, c.name);
  assert.equal(floorDiv(secs, 86_400n).toString(), c.expect.day, c.name);
  count("times");
}

// 5. lanes.json.
for (const c of cases("lanes.json")) {
  const ext = Object.fromEntries(c.input.ext_keys.map((k) => [k, {}]));
  assert.equal(log.laneOf({ op: c.input.op, schema: { ref: c.input.schema_ref }, ext }), c.expect.lane, c.name);
  count("lanes");
}

// 6. idem.json: "pneuma-idem/1", a zero byte, then each field as its length
//    in four bytes, big-endian, and its bytes (reading 17).
const carried = (v) => Buffer.from(v.utf8_hex, "hex");
const field = (bytes) => {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(bytes.length);
  return Buffer.concat([length, bytes]);
};
function idem(input) {
  const ascii = (s) => Buffer.from(s, "ascii");
  let fields;
  if (input.form === "turn") {
    const [tag, value] =
      input.delivery.event !== undefined
        ? ["event", carried(input.delivery.event)]
        : ["witness", Buffer.from(input.delivery.witness_hex, "hex")];
    if (tag === "witness" && value.length !== 32) return { error: "bad-witness-hash" };
    const parts = [ascii(input.client), carried(input.session), carried(input.turn), ascii(input.path)];
    fields = [ascii("turn"), ...parts, ascii(tag), value];
  } else {
    assert.equal(input.form, "prompt");
    fields = [ascii("prompt"), ascii(input.client), carried(input.session), carried(input.prompt)];
  }
  const message = Buffer.concat([ascii("pneuma-idem/1"), Buffer.from([0]), ...fields.map(field)]);
  const key = Buffer.from(input.id_key_hex, "hex");
  if (key.length < 32) return { error: "short-key" };
  return { message_hex: message.toString("hex"), key: createHmac("sha256", key).update(message).digest("hex") };
}
for (const c of cases("idem.json")) {
  const got = idem(c.input);
  if (c.error !== undefined) assert.deepEqual(got, { error: c.error }, c.name);
  else assert.deepEqual(got, c.expect, c.name);
  count("keys");
}

// With --rust OUT: the crate's ids, canonical texts and ats agree with
// CER's, case by case and every case; CER's go back to OUT/node.json.
if (args.rust !== null) {
  const rust = readJson(join(args.rust, "rust.json"));
  const byName = (list) => new Map(list.map((x) => [x.name, x]));
  const theirs = byName(rust.objects);
  assert.deepEqual([...theirs.keys()], sealedCases.map((c) => c.name), "rust.json: the O cases, in order");
  for (const c of sealedCases) {
    const r = theirs.get(c.name);
    const got = cerObject(r.canonical, `rust.json: ${c.name}`);
    assert.equal(got.id, r.id, `rust.json: ${c.name}`);
    assert.equal(got.canonical, r.canonical, `rust.json: ${c.name}`);
    assert.deepEqual(r, c, `rust.json: ${c.name}`);
    count("Rust objects");
  }
  assert.deepEqual(rust.ats, atCases, "rust.json: the ats");
  counts["Rust ats"] = rust.ats.length;
  writeFileSync(join(args.rust, "node.json"), `${JSON.stringify({ objects: sealedCases, ats: atCases })}\n`);
}

const summary = Object.entries(counts)
  .map(([what, n]) => `${n} ${what}`)
  .join(", ");
console.log(`profile: CER's JavaScript at ${pin.rev} agrees: ${summary}`);
