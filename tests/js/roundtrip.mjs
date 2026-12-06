// T15 in Node (docs/spikes/codes-and-walks.md, section 5): the 194-bit code
// through JSON, an MCP message, BigInt and an export file. A code stays a
// string from end to end; arithmetic on it uses BigInt, never Number.
//
//   node tests/js/roundtrip.mjs             checks the committed vectors
//   node tests/js/roundtrip.mjs --rust DIR  also checks the files a Rust test
//                                           wrote to DIR, and writes Node's
//                                           own copies there for it to read

import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const vectors = join(root, "spikes", "vectors");
const readJson = (path) => JSON.parse(readFileSync(path, "utf8"));

const rt = readJson(join(vectors, "round-trip.json"));
const records = readJson(join(vectors, "records.json")).records;
const lattice = readJson(join(vectors, "dictionaries", "pneuma-lattice-0.json"));
const code = rt.code;
let checks = 0;
const check = (fn) => {
  fn();
  checks += 1;
};

// A value at a path such as `records[0].codes.place[0].coordinate`.
function at(value, path) {
  for (const part of path.match(/[^.[\]]+/g)) {
    value = /^[0-9]+$/.test(part) ? value[Number.parseInt(part, 10)] : value[part];
  }
  return value;
}

// The same, where the path may start `JSON.parse(<path>).`: a member that
// holds JSON text, as an MCP host that reads only text content sees it.
function mcpAt(message, path) {
  const m = path.match(/^JSON\.parse\((.+?)\)\.(.+)$/);
  return m ? at(JSON.parse(at(message, m[1])), m[2]) : at(message, path);
}

// coordinate/0's decode under a dictionary, with BigInt: each prime in
// ascending order, with its exponent.
function decode(dictionary, text) {
  assert.equal(typeof text, "string");
  assert.match(text, /^[1-9][0-9]*$/);
  let left = BigInt(text);
  const out = [];
  for (const facet of dictionary.facets) {
    const p = BigInt(facet.prime);
    let exponent = 0;
    while (left % p === 0n) {
      left /= p;
      exponent += 1;
    }
    if (exponent > 0) out.push({ id: facet.id, exponent });
  }
  assert.equal(left, 1n, "a factor outside the dictionary");
  return out;
}

function checkMessage(text, label) {
  const message = JSON.parse(text);
  for (const path of rt.mcp_paths) {
    check(() => assert.equal(typeof mcpAt(message, path), "string", `${label}: ${path}`));
    check(() => assert.equal(mcpAt(message, path), code, `${label}: ${path}`));
  }
  // Serialise and parse again: still the same string.
  const again = JSON.parse(JSON.stringify(message));
  for (const path of rt.mcp_paths) check(() => assert.equal(mcpAt(again, path), code, `${label}: again`));
  check(() => assert.equal(JSON.stringify(message), rt.mcp_message, `${label}: same bytes`));
  return message;
}

function checkExport(text, label) {
  const exported = JSON.parse(text);
  check(() => assert.equal(at(exported, rt.export_path), code, label));
  check(() => assert.deepEqual(at(exported, "records[0].codes.place[0]"), rt.tagged, label));
  check(() => assert.deepEqual(decode(lattice, at(exported, rt.export_path)), rt.facets, label));
  check(() => assert.equal(JSON.stringify(exported, null, 2) + "\n", rt.export_file, `${label}: same bytes`));
  return exported;
}

// 1. The walk of the record encodes to the code: the product of its
//    lattice steps' primes. Its kinds steps go into another code.
const record = records.find((r) => r.name === rt.record);
const primeOf = new Map(lattice.facets.map((f) => [f.id, BigInt(f.prime)]));
let product = 1n;
for (const step of record.expect.walks.place) {
  if (/^b[0-9]+\.p[0-9]$/.test(step)) product *= primeOf.get(step);
}
check(() => assert.equal(product.toString(), code));
check(() => assert.equal(record.expect.codes[0].coordinate, code));

// 2. The MCP message, at both paths.
checkMessage(rt.mcp_message, "vector");

// 3. BigInt keeps every digit; the bit length and the divisibility checks.
const n = BigInt(code);
check(() => assert.equal(n.toString(), code));
check(() => assert.equal(n.toString(2).length, rt.bits));
check(() => assert.equal(code.length, rt.digits));
for (const c of rt.bigint_checks) {
  check(() => assert.equal(n % BigInt(c.query) === 0n, c.divides, c.what));
}

// 4. The export file.
checkExport(rt.export_file, "vector");

// 5. The number form fails as it should: JSON.parse makes it a double whose
//    exact value is not the code.
const asNumber = JSON.parse(rt.as_json_number.text).coordinate;
check(() => assert.equal(typeof asNumber, "number"));
check(() => assert.equal(Number.isSafeInteger(asNumber), false));
check(() => assert.equal(String(asNumber), rt.as_double.shortest));
check(() => assert.equal(BigInt(asNumber).toString(), rt.as_double.exact_value_of_that_double));
check(() => assert.notEqual(BigInt(asNumber).toString(), code));
// Why the test uses the 194-bit code: the two-citation Text+Actions code
// is past 2^53 − 1 yet survives a double, being a multiple of 8 below
// 2^55. A test on it alone would pass with the bug it is meant to catch.
const two = records.find((r) => r.name === "two-citations-text-actions").expect.codes[0].coordinate;
check(() => assert.equal(Number.isSafeInteger(Number(two)), false));
check(() => assert.equal(BigInt(Number(two)).toString(), two));

// With --rust DIR: what the Rust test wrote, and Node's copies back.
const flag = process.argv.indexOf("--rust");
if (flag !== -1) {
  const dir = process.argv[flag + 1];
  assert.ok(dir, "--rust needs a directory");
  const message = checkMessage(readFileSync(join(dir, "mcp.json"), "utf8"), "rust");
  const exported = checkExport(readFileSync(join(dir, "export.json"), "utf8"), "rust");
  writeFileSync(join(dir, "node-mcp.json"), JSON.stringify(message));
  writeFileSync(join(dir, "node-export.json"), JSON.stringify(exported, null, 2) + "\n");
  const theirs = at(exported, rt.export_path);
  writeFileSync(
    join(dir, "node-bigint.json"),
    JSON.stringify({ code: BigInt(theirs).toString(), times462: (BigInt(theirs) * 462n).toString() }) + "\n",
  );
}

console.log(`round trip: ${checks} checks passed${flag === -1 ? "" : ", Rust's files included"}`);
