# What the index snapshot's bytes and a load's memory are made of

[E54-T01](../tickets/E54-T01-snapshot-parts.md). Figures from the scale job of CI run [51333875059](https://github.com/Berigny/pneuma/actions/runs/51333875059) at `3bd4d92`, on a Linux runner with 4 cores, seed 193, where the snapshot still held the index's text form (`pneuma-exact-index/0`). The scale job passed. The run as a whole is marked failed because its macOS job was cancelled for want of a runner. Nothing here is modelled.

## The bytes

| | 8,000 records | 50,000 records |
|---|---|---|
| Records the index holds | 1,633 | 10,203 |
| Posting rows, one for each scope and term | 146,616 | 573,627 |
| Record ids spelled in those rows | 335,537 | 2,094,389 |
| Header | 102 bytes | 103 bytes |
| Record lines | 230,030 bytes (0.6%) | 1,446,565 bytes (0.7%) |
| Each row's scope and term id | 12,169,128 bytes (33.3%) | 47,611,041 bytes (23.8%) |
| The record ids the rows spell | 24,158,664 bytes (66.1%) | 150,796,008 bytes (75.5%) |
| **The text form** | **36,557,924 bytes** | **199,853,717 bytes** |
| The sealed file | 36,558,833 bytes | 199,854,628 bytes |

Three quarters of the snapshot at 50,000 records is record ids written again in every row that holds them, 72 bytes each. Most of the rest is each row's scope and term id, 83 bytes a row. The records themselves are under 1%. The sealed file adds 911 bytes: the header, the nonce, the tag and the binding.

## A load's memory

| | 8,000 records | 50,000 records |
|---|---|---|
| Most a load added (`peak_added_bytes`) | 89,378,816 | 439,951,360 |
| Still held when it finished (`held_added_bytes`) | 32,014,336 | 102,809,600 |
| Held only while it ran | 57,364,480 | 337,141,760 |
| Load, p95 | 0.229 s | 1.284 s |

A finished load holds the open vault and the index. While it runs it also holds the sealed bytes it read and the opened copy of them. At 50,000 records twice the sealed file is 399.7 MB, and the peak is 440.0 MB, which leaves 40.2 MB: about what the open vault holds before any index is built. At 8,000 records the same sum leaves 16.3 MB. So the peak is the two copies of the snapshot, held at once, before the index exists. The job reads one peak for the whole load, so this is what the sums are consistent with, not a reading of each buffer.

## What follows

- The size of the snapshot sets the peak, twice over. Writing each record id once removes three quarters of it, with no change to how it is sealed. That is [E54-T03](../tickets/E54-T03-compact-body.md).
- A term id is 32 hex digits in a row. Writing it as 16 bytes would save about 9 MB more at 50,000 records and would make the saved form binary. It is not proposed.
- Opening the snapshot in pieces removes one of the two copies. Once the snapshot is small, that copy is small too, so [E54-T04](../tickets/E54-T04-sealed-pieces.md) is weighed again in its Result with the figures after E54-T03.

## Where the third audit's figures differ

The audit modelled a 10.1 MB snapshot and a 10.2 MB peak from an index of per-place rows of prime factors, with one small number for each record. The index has no such rows. It holds term ids by scope, 573,627 rows of them at 50,000 records, and a term id cannot be made smaller than the 16 bytes it is. Its 97 ms load assumed that layout too.
