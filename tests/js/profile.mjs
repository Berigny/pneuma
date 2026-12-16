// Foundation step F2.3 (docs/contracts/profile.md, section 12): every
// profile vector through the evidence store's JavaScript reference, which
// came from CER at commit 015d60cd with the store's crates and is kept byte
// for byte under evidence/tools/reference/ (evidence/README.md). Python
// wrote the vectors and the crate's tests read them; here a second
// implementation computes each value again.
//
// - objects.json: the reference's checkObject (log.mjs) accepts every
//   sealed object, objectId (evidence.mjs:154) gives its id, and seal
//   (:159) of the object without its id gives that id and the same
//   canonical text; laneOf gives its lane, the reference's digest of O7's
//   inline rule set its hash, and its sha256 of each schema file's bytes
//   O10's hash and every object's schema.hash.
// - bad.json: every refused object, which the vectors hold unsealed, passes
//   the reference's own check once its seal gives it an id, so the profile
//   check alone refuses it (reading 15).
// - at.json: every deterministic at is formatMillis (log.mjs:190) of
//   serviceAt (:185) of the read time and the prev times.
// - periods.json: parseTimestamp's seconds and nanoseconds, and the period
//   and day by floor division in BigInt.
// - lanes.json: laneOf.
// - idem.json: each message built again from its parts, and each key an
//   HMAC-SHA256 through node:crypto, or the refusal's code. The reference
//   has no part in the key, so this is a third implementation, not a check
//   against it.
//
//   node tests/js/profile.mjs                       checks the committed
//                                                   vectors with the
//                                                   reference in evidence/
//   node tests/js/profile.mjs --reference DIR       uses the reference in
//                                                   DIR instead, laid out
//                                                   as evidence/ is; a test
//                                                   plants faults there
//   node tests/js/profile.mjs --vectors V           checks the six files in
//                                                   V instead, which must
//                                                   hold nothing else; a
//                                                   test plants faults there
//   node tests/js/profile.mjs --rust OUT            also checks the ids and
//                                                   ats a Rust test wrote to
//                                                   OUT/rust.json, and writes
//                                                   the reference's to
//                                                   OUT/node.json
//
// Every file of the reference the script reads, in DIR or in evidence/,
// must have the SHA-256 evidence/SHA256SUMS lists for it; the script fails
// otherwise. It only reads DIR.

import assert from "node:assert/strict";
import { createHash, createHmac } from "node:crypto";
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

// The reference's folder, and the SHA-256 of each file this script reads
// from it, as evidence/SHA256SUMS lists them.
const kept = new Map(
  readFileSync(join(root, "evidence", "SHA256SUMS"), "utf8")
    .split("\n")
    .filter((line) => line !== "")
    .map((line) => {
      const [digest, path] = line.split("  ");
      return [path, digest];
    }),
);

function parseArgs(argv) {
  const out = { reference: join(root, "evidence"), rust: null, vectors: null };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--reference" || arg === "--rust" || arg === "--vectors") {
      assert.ok(argv[i + 1] !== undefined, `${arg} needs a directory`);
      out[arg.slice(2)] = resolve(argv[i + 1]);
      i += 1;
    } else assert.fail(`unknown argument ${arg}`);
  }
  return out;
}

const args = parseArgs(process.argv.slice(2));
const vectors = args.vectors ?? join(root, "spikes", "vectors", "profile");

// Each file the script reads from the reference has the bytes it was kept
// at: the two modules and the schemas log.mjs reads beside them.
const used = [
  "tools/reference/evidence.mjs",
  "tools/reference/log.mjs",
  "spec/schema/store-genesis-0.schema.json",
  "spec/schema/checkpoint-0.schema.json",
];
for (const file of used) {
  const want = kept.get(file);
  assert.ok(want !== undefined, `evidence/SHA256SUMS does not list ${file}`);
  const got = createHash("sha256").update(readFileSync(join(args.reference, file))).digest("hex");
  assert.equal(got, want, `${file} in ${args.reference} is not the kept copy`);
}

// Every file of the folder is one of the six this script checks.
assert.deepEqual(readdirSync(vectors).sort(), files, `the vectors folder ${vectors} holds other files`);

const reference = (file) => import(pathToFileURL(join(args.reference, "tools", "reference", file)).href);
const ev = await reference("evidence.mjs");
const log = await reference("log.mjs");
const counts = {};
const count = (what) => {
  counts[what] = (counts[what] ?? 0) + 1;
};

// The schema files' hashes through the reference's sha256 of their bytes.
const schemaHash = new Map();
for (const file of readdirSync(schemas).sort()) {
  assert.match(file, /^[a-z-]+@1\.json$/, file);
  schemaHash.set(`pneuma/${file.slice(0, -".json".length)}`, ev.sha256(readFileSync(join(schemas, file))));
}

// An object, its id and canonical text, and its lane, as the reference gives them.
function referenceObject(text, label) {
  let obj;
  try {
    obj = log.checkObject(text);
  } catch (err) {
    assert.fail(`${label}: the reference refuses the object: ${err.code ?? err}`);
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
  const got = referenceObject(c.expect.canonical, c.name);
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

// 2. bad.json: the reference accepts every refused object once sealed.
for (const c of cases("bad.json")) {
  const unsealed = ev.parseStrict(c.input.object);
  assert.equal(unsealed.id, undefined, `${c.name}: held unsealed`);
  referenceObject(ev.canonicalize(ev.seal(unsealed)), c.name);
  count("refused objects");
}

// 3. at.json.
const time = (text, label) => {
  const t = log.parseTimestamp(text);
  assert.ok(t !== null, `${label}: the reference does not parse ${text}`);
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
// the reference's, case by case and every case; the reference's values go
// back to OUT/node.json.
if (args.rust !== null) {
  const rust = readJson(join(args.rust, "rust.json"));
  const byName = (list) => new Map(list.map((x) => [x.name, x]));
  const theirs = byName(rust.objects);
  assert.deepEqual([...theirs.keys()], sealedCases.map((c) => c.name), "rust.json: the O cases, in order");
  for (const c of sealedCases) {
    const r = theirs.get(c.name);
    const got = referenceObject(r.canonical, `rust.json: ${c.name}`);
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
console.log(`profile: the JavaScript reference agrees: ${summary}`);
