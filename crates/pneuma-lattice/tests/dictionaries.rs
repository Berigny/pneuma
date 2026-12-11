//! T1 to T3 (spec section 1.6), and the lattice's layout against
//! `spikes/vectors/lattice.json`.

// Reads the vectors and CER's checkout from disk, and runs rustc and cargo
// to find that checkout, which the library never does.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

use evidence_coordinate::{Dictionary, Error, Values};
use pneuma_lattice::dictionaries::sha256_id;
use pneuma_lattice::{
    block_kind, block_name, lattice_routes, modes_of, route_outward, BlockKind, Category,
    Dictionaries, DictionaryName, Mode, Place, Position, Step, LATTICE_PROFILE, NEXT_PRIME, PAIRS,
    PRIMES, TRIOS,
};
use serde_json::Value;

fn vectors() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/vectors")
}

fn read_json(name: &str) -> Value {
    let bytes = std::fs::read(vectors().join(name)).expect("vector file");
    serde_json::from_slice(&bytes).expect("vector JSON")
}

/// The host's target triple, from the `host:` line of `rustc -vV`.
fn host_triple() -> String {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let out = Command::new(rustc)
        .arg("-vV")
        .output()
        .expect("rustc -vV runs");
    assert!(out.status.success(), "rustc -vV failed");
    String::from_utf8(out.stdout)
        .expect("rustc -vV prints UTF-8")
        .lines()
        .find_map(|l| l.strip_prefix("host: "))
        .expect("rustc -vV names the host")
        .trim()
        .to_string()
}

/// The CER checkout cargo built evidence-coordinate from: the pinned commit.
///
/// `cargo metadata` runs offline and filtered to the host: unfiltered, it
/// needs every package in Cargo.lock on disk, including ones only other
/// platforms build, which a fresh runner never downloads.
fn cer_root() -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let out = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--offline"])
        .args(["--filter-platform", &host_triple()])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo metadata runs");
    assert!(
        out.status.success(),
        "cargo metadata: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let meta: Value = serde_json::from_slice(&out.stdout).expect("metadata JSON");
    let package = meta["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .find(|p| p["name"] == "evidence-coordinate")
        .expect("evidence-coordinate in the graph");
    assert!(
        package["id"]
            .as_str()
            .is_some_and(|id| id.contains("015d60cd31265d56bf155ece4e653e0afcad8ed5")),
        "evidence-coordinate is not at the pinned commit: {}",
        package["id"]
    );
    let manifest = PathBuf::from(package["manifest_path"].as_str().expect("manifest path"));
    manifest
        .ancestors()
        .nth(3)
        .expect("crates/evidence-coordinate/Cargo.toml")
        .to_path_buf()
}

#[test]
fn t1_every_dictionary_loads_through_cer_with_its_listed_id() {
    let lattice = read_json("lattice.json");
    let listed = lattice["dictionaries"].as_array().expect("dictionaries");
    assert_eq!(listed.len(), 703);
    let names = DictionaryName::all();
    assert_eq!(names.len(), 703);
    for (entry, name) in listed.iter().zip(&names) {
        let profile = entry["profile"].as_str().expect("profile");
        let id = entry["id"].as_str().expect("id");
        // Listed in the same order as DictionaryName::all, and each profile
        // reads back to its name.
        assert_eq!(name.profile(), profile);
        assert_eq!(DictionaryName::from_profile(profile), Some(*name));
        let canonical = name.canonical();
        let d = Dictionary::parse(canonical.as_bytes()).expect("CER's loader accepts it");
        assert_eq!(d.id(), id, "{profile}");
        assert_eq!(d.profile(), profile);
        // The id is the SHA-256 of the canonical form, computed here
        // independently of CER.
        assert_eq!(sha256_id(canonical.as_bytes()), id, "{profile}");
        // A committed file loads to the same id as the dictionary built in
        // code.
        if let Some(file) = entry["file"].as_str() {
            let bytes = std::fs::read(vectors().join(file)).expect("dictionary file");
            let from_file = Dictionary::parse(&bytes).expect("the file loads");
            assert_eq!(from_file.id(), id, "{file}");
            assert_eq!(from_file, d, "{file}");
            assert_ne!(
                sha256_id(&bytes),
                id,
                "the id is of the canonical form, not of the file"
            );
        }
    }
}

#[test]
fn t1_the_canonical_form_is_rfc_8785_as_cer_writes_it() {
    let lattice = DictionaryName::Lattice.canonical();
    assert_eq!(lattice.len(), 8552);
    assert!(lattice.starts_with(r#"{"facets":[{"id":"b0.p0","prime":2},{"id":"b0.p1","prime":3},"#));
    assert!(lattice.ends_with(
        r#"{"name":"b9","values":"multiset"}],"profile":"pneuma-lattice/0","v":"coordinate-dictionary/0"}"#
    ));
    assert_eq!(
        sha256_id(lattice.as_bytes()),
        "sha256:23f0f24b8550ac116dc3c8500d1afddf7be6414253d4938d520a44eae06f41b2"
    );
    for name in [
        DictionaryName::Lattice,
        DictionaryName::Kinds(Category::parse("b12").unwrap()),
        DictionaryName::Kinds(Category::parse("b12-s3").unwrap()),
        DictionaryName::Kinds(Category::parse("b26-s26").unwrap()),
    ] {
        let text = name.canonical();
        let value = evidence_core::json::parse(text.as_bytes()).expect("valid JSON");
        assert_eq!(evidence_core::canon::canonicalize(&value), text, "{name}");
    }
    let samples = [
        (
            "pneuma-kinds-b12/0",
            "sha256:723167d5e6c3dd54ecfef836446e96b8ca6a2b4d4dd0a95ef7cd3a22debebb4d",
        ),
        (
            "pneuma-kinds-b12-s3/0",
            "sha256:35a47b09cbd5f658e8847fcb156fef443c51157b6526e2f77d7dd05d45e2f358",
        ),
    ];
    for (profile, id) in samples {
        let name = DictionaryName::from_profile(profile).unwrap();
        assert_eq!(sha256_id(name.canonical().as_bytes()), id);
    }
}

#[test]
fn t1_dictionaries_load_and_look_up() {
    let all = Dictionaries::load().expect("all 703 load");
    assert_eq!(all.len(), 703);
    assert!(!all.is_empty());
    assert_eq!(all.lattice().profile(), LATTICE_PROFILE);
    // A name displays as its profile id.
    for name in DictionaryName::all() {
        assert_eq!(name.to_string(), name.profile());
    }
    let b12 = all.by_profile("pneuma-kinds-b12/0").expect("held");
    let (name, by_id) = all.by_id(b12.id()).expect("held by id");
    assert_eq!(name.profile(), "pneuma-kinds-b12/0");
    assert_eq!(by_id, b12);
    // The core has no kinds, and paths stop at depth 3. The names
    // themselves are refused, not only missing from what was loaded.
    assert!(all.by_profile("pneuma-kinds-b0/0").is_none());
    assert!(all.by_profile("pneuma-kinds-b12-s3-s5/0").is_none());
    assert_eq!(DictionaryName::from_profile("pneuma-kinds-b0/0"), None);
    assert_eq!(
        DictionaryName::from_profile("pneuma-kinds-b12-s3-s5/0"),
        None
    );
    assert_eq!(DictionaryName::kinds(Category::CORE), None);
    let depth_3 = Category::parse("b12-s3-s5").unwrap();
    assert_eq!(depth_3.depth(), 3);
    assert_eq!(DictionaryName::kinds(depth_3), None);
    let depth_2 = Category::parse("b12-s3").unwrap();
    assert_eq!(
        DictionaryName::kinds(depth_2),
        Some(DictionaryName::Kinds(depth_2))
    );
    assert!(all.by_profile("pneuma-kinds-b12/1").is_none());
    assert!(all.by_id("sha256:0000").is_none());
    // A category's primes are in the dictionary that holds it.
    let kind = Category::parse("b12-s3").unwrap();
    assert_eq!(all.holding(kind).profile(), "pneuma-kinds-b12/0");
    assert_eq!(
        all.holding(Category::block(12).unwrap()).profile(),
        LATTICE_PROFILE
    );
    // A position's facet id is named only by the dictionary that holds it.
    let b12 = Category::block(12).unwrap();
    let node_0 = Position::node(0);
    let in_lattice = DictionaryName::Lattice;
    let in_kinds = DictionaryName::Kinds(b12);
    assert_eq!(in_lattice.facet(b12, node_0).as_deref(), Some("b12.p2"));
    assert_eq!(in_kinds.facet(kind, node_0).as_deref(), Some("s3.p2"));
    assert_eq!(in_lattice.facet(kind, node_0), None);
    assert_eq!(in_kinds.facet(b12, node_0), None);
}

#[test]
fn t2_the_lattice_follows_the_rule() {
    let all = Dictionaries::load().unwrap();
    let d = all.lattice();
    assert_eq!(d.facets().len(), 270);
    for (n, facet) in d.facets().iter().enumerate() {
        assert_eq!(facet.id(), format!("b{}.p{}", n / 10, n % 10));
        assert_eq!(facet.prime(), PRIMES[n]);
    }
    let families: Vec<&str> = d.families().iter().map(|f| f.name()).collect();
    let mut sorted = families.clone();
    sorted.sort();
    assert_eq!(families, sorted, "families in code point order");
    assert_eq!(&families[..4], ["b0", "b1", "b10", "b11"]);
    assert_eq!(families.len(), 27);
    assert!(d.families().iter().all(|f| f.values() == Values::Multiset));

    // Every kinds dictionary: 260 facets sM.p<i> at P[10M + i], 31 to 1733.
    for name in DictionaryName::all().into_iter().skip(1) {
        let k = all.get(name).unwrap();
        assert_eq!(k.facets().len(), 260);
        assert_eq!(k.facets()[0].prime(), 31);
        assert_eq!(k.facets()[259].prime(), 1733);
        for (n, facet) in k.facets().iter().enumerate() {
            assert_eq!(facet.id(), format!("s{}.p{}", n / 10 + 1, n % 10));
            assert_eq!(facet.prime(), PRIMES[n + 10]);
        }
        assert!(k.families().iter().all(|f| f.values() == Values::Multiset));
    }
}

#[test]
fn t2_blocks_0_to_6_hold_the_primes_of_kernel_2_with_other_meanings() {
    let cer = cer_root();
    let vec = cer.join("test-vectors/coordinate");
    let bytes =
        std::fs::read(vec.join("dictionaries/valid/kernel-2.json")).expect("CER's kernel/2 vector");
    let k2 = Dictionary::parse(&bytes).expect("kernel/2 loads");
    assert_eq!(k2.profile(), "kernel/2");
    let k2_primes: Vec<u32> = k2.facets().iter().map(|f| f.prime()).collect();
    assert_eq!(k2_primes, PRIMES[..70]);
    assert!(k2.families().iter().all(|f| f.values() == Values::Multiset));
    let all = Dictionaries::load().unwrap();
    assert_ne!(k2.id(), all.lattice().id());
    // The same primes with another profile: a code is read only with its
    // dictionary.
    assert_eq!(k2.decode("5").unwrap()[0].id, "universal.unclassified");
    assert_eq!(all.lattice().decode("5").unwrap()[0].id, "b0.p2");
    // The id CER's own vector file lists.
    let listed: Value =
        serde_json::from_slice(&std::fs::read(vec.join("dictionaries.json")).unwrap()).unwrap();
    let entry = listed["valid"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "kernel-2")
        .unwrap();
    assert_eq!(entry["id"], k2.id());
}

#[test]
fn t3_the_703_ids_are_distinct() {
    let all = Dictionaries::load().unwrap();
    let ids: BTreeSet<&str> = DictionaryName::all()
        .into_iter()
        .map(|n| all.get(n).unwrap().id())
        .collect();
    assert_eq!(ids.len(), 703);
}

#[test]
fn primes_and_the_prime_after_them() {
    assert_eq!(PRIMES[0], 2);
    assert_eq!(PRIMES[269], 1733);
    let lattice = read_json("lattice.json");
    let listed: Vec<u64> = lattice["primes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_u64().unwrap())
        .collect();
    assert_eq!(listed, PRIMES.map(u64::from));
    // 1741 is the next prime, and no pneuma dictionary holds it.
    assert!((1734..NEXT_PRIME).all(|n| (2..n).any(|d| n % d == 0)));
    assert!((2..NEXT_PRIME).all(|d| !NEXT_PRIME.is_multiple_of(d)));
    let all = Dictionaries::load().unwrap();
    for name in [
        DictionaryName::Lattice,
        DictionaryName::from_profile("pneuma-kinds-b26-s26/0").unwrap(),
    ] {
        assert_eq!(
            all.get(name).unwrap().decode("1741"),
            Err(Error::UnknownFactor)
        );
    }
    // The primes design section 3 quotes.
    let text = Category::block(1).unwrap();
    let text_actions = Category::block(12).unwrap();
    assert_eq!(
        [
            Position::CONSTRAINT,
            Position::ADAPTATION,
            Position::node(0),
            Position::node(3)
        ]
        .map(|p| text.prime(p)),
        [31, 37, 41, 53]
    );
    assert_eq!(
        [
            Position::CONSTRAINT,
            Position::ADAPTATION,
            Position::node(0)
        ]
        .map(|p| text_actions.prime(p)),
        [661, 673, 677]
    );
    assert_eq!(Category::block(15).unwrap().prime(Position::node(0)), 883);
    let modes = [
        (1, 31, 37),
        (2, 73, 79),
        (3, 127, 131),
        (4, 179, 181),
        (5, 233, 239),
        (6, 283, 293),
    ];
    for (b, constraint, adaptation) in modes {
        let c = Category::block(b).unwrap();
        assert_eq!(
            (c.prime(Position::CONSTRAINT), c.prime(Position::ADAPTATION)),
            (constraint, adaptation)
        );
    }
}

#[test]
fn blocks_positions_and_routes_match_lattice_json() {
    let lattice = read_json("lattice.json");
    for (b, block) in lattice["blocks"].as_array().unwrap().iter().enumerate() {
        let b = b as u8;
        let kind = match block_kind(b).unwrap() {
            BlockKind::Core => "core",
            BlockKind::Mode => "mode",
            BlockKind::Pair => "pair",
            BlockKind::Trio => "trio",
        };
        assert_eq!(block["block"], u64::from(b));
        assert_eq!(block["kind"], kind);
        assert_eq!(block["name"], block_name(b));
        assert_eq!(block["family"], format!("b{b}"));
        let modes: Vec<u64> = modes_of(b).iter().map(|m| u64::from(m.block())).collect();
        assert_eq!(block["modes"], serde_json::json!(modes));
        let c = Category::block(b).unwrap();
        let primes: Vec<u32> = Position::all().map(|p| c.prime(p)).collect();
        assert_eq!(block["primes"], serde_json::json!(primes));
    }
    for (i, position) in lattice["positions"].as_array().unwrap().iter().enumerate() {
        assert_eq!(
            position["core_prime"],
            Category::CORE.prime(Position::new(i as u8).unwrap())
        );
    }
    assert_eq!(Category::block(27), None);
    let routes: Vec<[u8; 2]> = serde_json::from_value(lattice["lattice_routes"].clone()).unwrap();
    assert_eq!(routes, lattice_routes());
    assert_eq!(routes.len(), 74);
}

/// Each position reads as `lattice.json` names it: constraint and adaptation are the
/// centre, and node k is a rest node for 0, 2, 4 and 6, a step node for 1
/// and 5, and an exit node for 3 and 7 (spec section 1.2; design 2).
#[test]
fn positions_are_truth_care_and_rest_step_and_exit_nodes() {
    let lattice = read_json("lattice.json");
    let listed = lattice["positions"].as_array().unwrap();
    assert_eq!(listed.len(), 10);
    for (position, entry) in Position::all().zip(listed) {
        assert_eq!(entry["position"], u64::from(position.index()));
        let name = entry["name"].as_str().unwrap();
        let node = name.strip_prefix("node ").map(|k| k.parse::<u8>().unwrap());
        assert_eq!(position.node_number(), node, "{name}");
        assert_eq!(position.is_centre(), node.is_none(), "{name}");
        let roles = [position.is_rest(), position.is_step(), position.is_exit()];
        let expected = match node {
            None => [false, false, false],
            Some(0 | 2 | 4 | 6) => [true, false, false],
            Some(1 | 5) => [false, true, false],
            Some(3 | 7) => [false, false, true],
            Some(k) => panic!("node {k}"),
        };
        assert_eq!(roles, expected, "{name}");
    }
    assert_eq!(Position::new(10), None);
}

/// A mode reads back from its block and from its plain name, as
/// `lattice.json` names the six mode blocks; no other block or name is a
/// mode.
#[test]
fn modes_read_back_from_their_blocks_and_names() {
    let lattice = read_json("lattice.json");
    let mut modes = Vec::new();
    for block in lattice["blocks"].as_array().unwrap() {
        let b = u8::try_from(block["block"].as_u64().unwrap()).unwrap();
        let name = block["name"].as_str().unwrap();
        if block["kind"] == "mode" {
            let mode = Mode::from_block(b).unwrap();
            assert_eq!((mode.block(), mode.name()), (b, name));
            assert_eq!(Mode::from_name(name), Some(mode));
            modes.push(mode);
        } else {
            assert_eq!(Mode::from_block(b), None, "{name}");
            assert_eq!(Mode::from_name(name), None, "{name}");
        }
    }
    assert_eq!(modes, Mode::ALL);
    assert_eq!(Mode::from_block(27), None);
    assert_eq!(Mode::from_name("text"), None);
}

/// A kind is joined only to its parent and its own kinds (spec section 3.2;
/// section 7, item 9): no route runs from a kind to any block of the
/// lattice, and a block reaches a kind only as its parent.
#[test]
fn kinds_route_only_to_their_parent_and_their_kinds() {
    let blocks: Vec<Category> = (0..27).filter_map(Category::block).collect();
    assert_eq!(blocks.len(), 27);
    for &top in &blocks[1..] {
        for s in 1..=26 {
            let kind = top.kind(s).unwrap();
            let mut kinds = vec![kind];
            kinds.extend((1..=26).map(|t| kind.kind(t).unwrap()));
            for k in kinds {
                for &b in &blocks {
                    assert!(!route_outward(k, b), "{k} out to {b}");
                    assert_eq!(route_outward(b, k), k.parent() == Some(b), "{b} out to {k}");
                }
                // Out to its own kinds only, never to a sibling's.
                if k.depth() == 2 {
                    for t in 1..=26 {
                        assert!(route_outward(k, k.kind(t).unwrap()));
                    }
                    let sibling = top.kind(s % 26 + 1).unwrap();
                    assert!(!route_outward(k, sibling));
                    assert!(!route_outward(k, sibling.kind(1).unwrap()));
                }
            }
        }
    }
}

#[test]
fn pairs_and_trios_are_the_only_lawful_blends() {
    // A pair joins two modes that are not opposite; a trio holds one mode
    // from each opposite pair; every pair inside a trio is a pair.
    let pairs: BTreeSet<[Mode; 2]> = PAIRS.iter().map(|(_, m)| sorted2(*m)).collect();
    let mut want = BTreeSet::new();
    for a in Mode::ALL {
        for b in Mode::ALL {
            if a < b && b != a.opposite() {
                want.insert([a, b]);
            }
        }
    }
    assert_eq!(pairs, want);
    assert_eq!(pairs.len(), 12);
    let trios: BTreeSet<[Mode; 3]> = TRIOS.iter().map(|(_, m)| *m).collect();
    let mut want = BTreeSet::new();
    for a in [Mode::Text, Mode::Motion] {
        for b in [Mode::Images, Mode::Measurements] {
            for c in [Mode::Sound, Mode::Actions] {
                let mut t = [a, b, c];
                t.sort();
                want.insert(t);
            }
        }
    }
    assert_eq!(trios, want);
    for (_, t) in TRIOS {
        for a in t {
            for b in t {
                if a < b {
                    assert!(pairs.contains(&[a, b]));
                }
            }
        }
    }
    assert_eq!(Mode::Text.opposite(), Mode::Motion);
    assert_eq!(Mode::Images.opposite(), Mode::Measurements);
    assert_eq!(Mode::Sound.opposite(), Mode::Actions);
    assert!(Mode::ALL.iter().all(|m| m.opposite().opposite() == *m));
}

fn sorted2(mut m: [Mode; 2]) -> [Mode; 2] {
    m.sort();
    m
}

#[test]
fn addresses_and_steps_read_and_write_back() {
    for text in [
        "b0",
        "b1",
        "b12",
        "b26",
        "b12-s3",
        "b12-s3-s5",
        "b26-s26-s26",
        "b1-s1",
    ] {
        let c = Category::parse(text).unwrap();
        assert_eq!(c.to_string(), text);
    }
    for text in [
        "",
        "b",
        "b27",
        "b01",
        "B1",
        "b1-",
        "b1-s",
        "b1-s0",
        "b1-s27",
        "b1-s01",
        "b0-s1",
        "b1-s1-s1-s1",
        "b1 ",
        "b١",
    ] {
        assert_eq!(Category::parse(text), None, "{text:?}");
    }
    for text in ["b0.p2", "b12-s3.p9", "b26-s26-s26.p0"] {
        assert_eq!(Step::parse(text).unwrap().to_string(), text);
    }
    // A place is any category but the core.
    for text in ["b1", "b12-s3", "b26-s26-s26"] {
        let place = Place::parse(text).unwrap();
        assert_eq!(place.to_string(), text);
        assert_eq!(Some(place.category()), Category::parse(text));
    }
    assert_eq!(Place::parse("b0"), None);
    assert_eq!(Place::parse("b27"), None);
    let kind = Step::parse("b12-s3.p2").unwrap();
    assert_eq!((kind.facet(), kind.prime()), ("s3.p2".to_string(), 137));
    let sound = Step::parse("b3.p2").unwrap();
    assert_eq!((sound.facet(), sound.prime()), ("b3.p2".to_string(), 137));
    assert_eq!(Step::from_lattice_prime(137), Some(sound));
    assert_eq!(Step::from_lattice_prime(4), None);
    assert_eq!(Step::from_lattice_prime(1741), None);
    // Lineage, parents and the dictionaries on a path.
    let c = Category::parse("b12-s3-s5").unwrap();
    let lineage: Vec<String> = c.lineage().map(|c| c.to_string()).collect();
    assert_eq!(lineage, ["b12", "b12-s3", "b12-s3-s5"]);
    assert_eq!(c.parent().unwrap().to_string(), "b12-s3");
    assert_eq!(Category::block(12).unwrap().parent(), None);
    let on_path: Vec<String> = DictionaryName::on_path(c)
        .iter()
        .map(|n| n.profile())
        .collect();
    assert_eq!(
        on_path,
        [
            LATTICE_PROFILE,
            "pneuma-kinds-b12/0",
            "pneuma-kinds-b12-s3/0"
        ]
    );
    assert_eq!(Category::CORE.kind(1), None);
    assert_eq!(c.kind(1), None);
}
