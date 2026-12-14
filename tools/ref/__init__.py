"""The Python reference for pneuma's contracts (docs/contracts/README.md).

Standard library only. Each contract's generator, tools/make_<name>_vectors.py,
is a thin script over this package:

    canon     the vector files' writer and the canonical bytes behind ids,
              lifted from the codes-and-walks spike
    envelope  the one shape every vector file has
    cases     the case ids in a contract's case tables, and which of them
              no vector case covers
    run       a generator's three modes: write, --check and --cer DIR
    manifest  tools/vectors.toml, which names the generator of each folder
              under spikes/vectors/, and the vectors job that runs them all

One module per contract joins these as each contract lands:

    reason    the rule engine pneuma-reason/0 (docs/contracts/reason.md)
    profile   the pneuma/0 profile: kinds, objects, ids, the profile check,
              time, lanes and the idempotency key (docs/contracts/profile.md)
    grades    bands, the exact product, display values, the counted and
              final grade, windows, the recall state and fade ticks
              (docs/contracts/grades.md)
    place     declared media types, the type list, the default place,
              evidencing a mode, the unmet and uncovered counts, and the
              overlap bands (docs/contracts/place.md)
    match     the compare and witness normalisations, citations, the text
              view, and Unicode's word-break test file read
              (docs/contracts/match.md)
    decide    the shipped rule sets through the reference engine: the
              shared fact builders, removal, and the place set's facts,
              run and decision (docs/contracts/decide.md)
    state     the log folded as of a seq: each record's items, grades,
              history, standing, place and links, and the events due
              (docs/contracts/state.md)
    subject   subject assertion shape and the status classifier
              (docs/contracts/subject-walk.md)
    passes    the pass map, its check, and each pass's O and X derived
              from a run (docs/contracts/subject-walk.md, section 2)
    similar   the integer test model: ASCII words, buckets, entries, the
              version, exact hundredths, search and the index file
              (docs/contracts/similar.md)
    xchacha   ChaCha20, HChaCha20, Poly1305 and their two AEADs, for the
              vault's vectors (docs/contracts/vault.md, section 1)
    vault     the blob and key-file layouts, the seeded stream and the
              witness and content hashes (docs/contracts/vault.md)
    recall    term normaliser v1, term ids, the exact index and its bytes,
              the refusals, the filters, the order, the answer through the
              recall set and the use record (docs/contracts/recall.md)
    synth     the scenario format pneuma-scenario/0, seeded pseudo-words,
              and a scenario's run over the modelled vault, each step's
              outcome (docs/contracts/synth.md)
"""

from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
