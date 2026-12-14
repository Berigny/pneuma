# Design-system evidence pilot

The first subject is `CerPagination` from the AIBU design-system repository.
Its catalogue and package-consumer tests already check keyboard behaviour.
The pilot uses the package-consumer test with a fresh host and a synthetic
fixture. It checks that Enter selects page 2 once, focus remains on the
current page button across the rerender, and a second Enter does not fire
another selection callback. The test exercises 320 and 1440 CSS pixels in
Chromium with Light mode active for the keyboard check.

## Names and scope

Use the public names `Cer.DesignSystem` and `CerPagination` verbatim. A
tested build is the component name, package version and exact SHA-256 of the
package bytes. The digest distinguishes builds which share a release version.
Each observation also names the viewport. The rule set uses lower-case
predicate names and a versioned Pneuma id. Evidence identifiers and
component names stay outside the coordinate keyspace.

## Phase 1 · Test the evidence boundary

In the design-system repository, run `npm ci`, install Chromium with
`npm exec -- playwright install chromium`, then run `npm run test:package`
with `CER_PACKAGE_REPORT` set to a fresh local file path. A successful suite
can produce a candidate `test-run` report with inputs and an output digest.
It carries the browser version and a scoped keyboard observation per
viewport.

In Pneuma, run from the repository root:

```sh
python3 -B -m unittest discover -s tools/tests -t tools -p test_design_system_evidence.py -v
```

| Test | Expected result |
|---|---|
| Both checked viewport observations name the selected build | Keyboard claim is warranted and replay reproduces it. |
| An observation is missing or belongs to another build | The selected build's claim is unknown and the engine requests a check. |
| Checked observations conflict for the same build | The result is unresolved and the engine requests a check. A checked regression alone calls for review. |
| The report is pasted, has an altered output, or lacks an independently pinned input | Admission refuses it. |

The tests simulate captured provenance with synthetic inputs. The
[admission contract](../contracts/ontology.md#41-admission) requires a
trusted hook or CI capture to supply provenance and verify the pins for a
real report.

## Phase 2 · Capture design and implementation evidence

Add one separately pinned design observation for the same component and
variant, such as a checked catalogue story or render. Run matching,
stale, conflicting and missing cases. Verify that each result names the
design and package revisions it actually used.

## Phase 3 · Open the kind and replay from the vault

After [the Epic 34 build handoff](../../development/epics/epic-40-shared-vocabularies/tickets/E40-T09-open-design-kind.md),
exercise the design-system kind with its eight nodes and O/X passes.
Admit captured reports through the ingester, then export and replay the
subject trace from the recorded profile, evidence and rule versions.
