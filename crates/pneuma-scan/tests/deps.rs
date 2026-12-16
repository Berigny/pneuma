//! The dependency rules (`docs/contracts/scan.md`, section 9), over the
//! metadata Cargo gives for fixture workspaces of stand-in crates.

// Runs Cargo on fixture workspaces and on the repository.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

mod common;

use common::{member, stand_in, Fixture};
use pneuma_scan::{deps, Cargo, CargoCommand, DepPolicy, ScanError, Sqlite};

/// The findings of the dependency rules over a fixture workspace.
fn found(f: &Fixture) -> Vec<String> {
    let cargo = CargoCommand::new(&f.root, &["--offline"]);
    let metadata = cargo.metadata().expect("cargo metadata on the fixture");
    deps(&metadata, &DepPolicy::REPOSITORY)
        .expect("the rules read the metadata")
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// A section of dependencies.
fn section(name: &str, lines: &[String]) -> String {
    format!("[{name}]\n{}\n", lines.join("\n"))
}

/// A stand-in that depends on others by path.
fn pulling(deps: &[&str]) -> String {
    let lines: Vec<String> = deps
        .iter()
        .map(|d| format!("{d} = {{ path = \"../{d}\" }}"))
        .collect();
    section("dependencies", &lines)
}

/// The SQLite stand-in at a version, with the feature the rule asks for.
fn sqlite(version: &'static str) -> (&'static str, &'static str, &'static str) {
    (
        "rusqlite",
        version,
        "[features]\nbundled = []\nother = []\n",
    )
}

/// Rewrites member `name`'s manifest with `licence`, a licence key or
/// nothing, in place of the fixture's; the crate then names no
/// dependencies.
fn licensed(f: &Fixture, name: &str, licence: &str) {
    f.write(
        &format!("crates/{name}/Cargo.toml"),
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n{licence}\n"
        )
        .as_bytes(),
    );
}

#[test]
fn s33_a_workspace_that_keeps_the_rules_passes() {
    let f = Fixture::empty();
    let synth = section(
        "dev-dependencies",
        &[stand_in(
            "rusqlite",
            "version = \"=0.43\", features = [\"bundled\"]",
        )],
    );
    let store = section(
        "dependencies",
        &[
            member("pneuma-evidence"),
            stand_in("rusqlite", "version = \"=0.43\", features = [\"bundled\"]"),
        ],
    );
    let vault = section(
        "dependencies",
        &[member("pneuma-store"), member("pneuma-profile")],
    );
    let recall = section(
        "dependencies",
        &[member("pneuma-similar"), member("pneuma-decide")],
    );
    f.workspace(
        &[
            ("pneuma-rules", ""),
            (
                "pneuma-profile",
                &section("dependencies", &[member("pneuma-evidence")]),
            ),
            (
                "pneuma-decide",
                &section("dependencies", &[member("pneuma-rules")]),
            ),
            ("pneuma-similar", ""),
            ("pneuma-recall", &recall),
            ("pneuma-evidence", ""),
            ("pneuma-store", &store),
            ("pneuma-vault", &vault),
            ("pneuma-synth", &synth),
        ],
        &[sqlite("0.43.0")],
    );
    assert_eq!(found(&f), Vec::<String>::new());
}

#[test]
fn s34_an_evidence_store_crate_in_the_rule_engine_s_tree_fails() {
    // Directly, as a dev-dependency, and through another crate.
    let f = Fixture::empty();
    let rules = format!(
        "{}{}",
        section(
            "dependencies",
            &[
                stand_in("pneuma-evidence", ""),
                member("pneuma-helper"),
                member("pneuma-other")
            ]
        ),
        section("dev-dependencies", &[stand_in("pneuma-coordinate", "")]),
    );
    f.workspace(
        &[
            ("pneuma-rules", &rules),
            (
                "pneuma-helper",
                &section("dependencies", &[stand_in("pneuma-log", "")]),
            ),
            (
                "pneuma-other",
                &section("dependencies", &[stand_in("pneuma-store", "")]),
            ),
        ],
        &[
            ("pneuma-evidence", "0.1.0", ""),
            ("pneuma-log", "0.1.0", ""),
            ("pneuma-coordinate", "0.1.0", ""),
            ("pneuma-store", "0.1.0", ""),
        ],
    );
    assert_eq!(
        found(&f),
        [
            "crates/pneuma-rules/Cargo.toml:0: pneuma-coordinate in its tree",
            "crates/pneuma-rules/Cargo.toml:0: pneuma-evidence in its tree",
            "crates/pneuma-rules/Cargo.toml:0: pneuma-log in its tree",
            // The rule engine is pure too, and the store is impure.
            "crates/pneuma-rules/Cargo.toml:0: pneuma-store in its normal tree",
            "crates/pneuma-rules/Cargo.toml:0: pneuma-store in its tree",
        ]
    );
    // A build-dependency of a dependency is in the tree; its
    // dev-dependency is not, and another crate may use the store.
    let f = Fixture::empty();
    let helper = format!(
        "{}{}",
        section("build-dependencies", &[stand_in("pneuma-log", "")]),
        section("dev-dependencies", &[stand_in("pneuma-evidence", "")]),
    );
    f.workspace(
        &[
            (
                "pneuma-rules",
                &section("dependencies", &[member("pneuma-helper")]),
            ),
            ("pneuma-helper", &helper),
            (
                "pneuma-profile",
                &section("dependencies", &[stand_in("pneuma-evidence", "")]),
            ),
        ],
        &[
            ("pneuma-evidence", "0.1.0", ""),
            ("pneuma-log", "0.1.0", ""),
        ],
    );
    assert_eq!(
        found(&f),
        ["crates/pneuma-rules/Cargo.toml:0: pneuma-log in its tree"]
    );
}

#[test]
fn s35_no_deciding_crate_reaches_the_similarity_crate() {
    let deciders = DepPolicy::REPOSITORY.deciders;
    let direct = section("dependencies", &[member("pneuma-similar")]);
    let mut members: Vec<(&str, &str)> = deciders
        .iter()
        .filter(|&&d| d != "pneuma-grade")
        .map(|&d| (d, direct.as_str()))
        .collect();
    // Through another crate, and as a dev-dependency.
    let grade = format!(
        "{}{}",
        section("dependencies", &[member("pneuma-helper")]),
        section("dev-dependencies", &[member("pneuma-similar")]),
    );
    members.push(("pneuma-grade", &grade));
    members.push(("pneuma-helper", &direct));
    // A crate that does not decide may use it.
    members.push(("pneuma-recall", &direct));
    members.push(("pneuma-similar", ""));
    let f = Fixture::empty();
    f.workspace(&members, &[]);
    let mut want: Vec<String> = deciders
        .iter()
        .map(|d| format!("crates/{d}/Cargo.toml:0: pneuma-similar in its tree"))
        .collect();
    want.sort();
    assert_eq!(found(&f), want);
    assert_eq!(deciders.len(), 7);
}

#[test]
fn s36_nothing_depends_on_the_test_crate() {
    let f = Fixture::empty();
    let synth = member("pneuma-synth");
    f.workspace(
        &[
            ("pneuma-synth", ""),
            (
                "pneuma-recall",
                &section("dependencies", std::slice::from_ref(&synth)),
            ),
            (
                "pneuma-idle",
                &section("dev-dependencies", std::slice::from_ref(&synth)),
            ),
            ("pneuma-verify", &section("build-dependencies", &[synth])),
        ],
        &[],
    );
    assert_eq!(
        found(&f),
        [
            "crates/pneuma-idle/Cargo.toml:0: pneuma-synth as a dev-dependency",
            "crates/pneuma-recall/Cargo.toml:0: pneuma-synth as a dependency",
            "crates/pneuma-verify/Cargo.toml:0: pneuma-synth as a build-dependency",
        ]
    );
}

#[test]
fn s37_no_crate_names_a_network_or_async_crate() {
    let f = Fixture::empty();
    let vault = format!(
        "{}{}{}{}",
        section("dependencies", &[stand_in("tokio", "")]),
        section("dev-dependencies", &[stand_in("rmcp", "")]),
        section("build-dependencies", &[stand_in("reqwest", "")]),
        // Renamed, and for another platform only.
        section(
            "target.'cfg(windows)'.dependencies",
            &["web = { package = \"hyper\", path = \"../../vendor/hyper\" }".to_owned()]
        ),
    );
    f.workspace(
        &[
            ("pneuma-vault", &vault),
            // Through another crate, outside the pure crates: allowed.
            (
                "pneuma-idle",
                &section("dependencies", &[stand_in("tower", "")]),
            ),
            // Optional, and never turned on.
            (
                "pneuma-recall",
                &section("dependencies", &[stand_in("hyper", "optional = true")]),
            ),
        ],
        &[
            ("tokio", "1.0.0", ""),
            ("rmcp", "1.0.0", ""),
            ("reqwest", "1.0.0", ""),
            ("hyper", "1.0.0", ""),
            ("tower", "1.0.0", &pulling(&["tokio"])),
        ],
    );
    assert_eq!(
        found(&f),
        [
            "crates/pneuma-recall/Cargo.toml:0: hyper as a dependency",
            "crates/pneuma-vault/Cargo.toml:0: hyper as a dependency",
            "crates/pneuma-vault/Cargo.toml:0: reqwest as a build-dependency",
            "crates/pneuma-vault/Cargo.toml:0: rmcp as a dev-dependency",
            "crates/pneuma-vault/Cargo.toml:0: tokio as a dependency",
        ]
    );
}

/// The findings of a workspace where `crate_name` names the SQLite
/// stand-in at `version` in the given section, with `keys`.
fn sqlite_case(crate_name: &str, kind: &str, keys: &str, version: &'static str) -> Vec<String> {
    let f = Fixture::empty();
    let sections = section(kind, &[stand_in("rusqlite", keys)]);
    f.workspace(&[(crate_name, &sections)], &[sqlite(version)]);
    found(&f)
}

#[test]
fn s38_sqlite_only_as_the_store_s_and_the_test_crate_s_exact_dependencies() {
    let exact = "version = \"=0.43\", features = [\"bundled\"]";
    assert!(sqlite_case("pneuma-store", "dependencies", exact, "0.43.0").is_empty());
    assert!(sqlite_case("pneuma-synth", "dev-dependencies", exact, "0.43.0").is_empty());
    // Any other crate, or any other kind.
    for (name, kind, what) in [
        (
            "pneuma-store",
            "dev-dependencies",
            "rusqlite as a dev-dependency",
        ),
        (
            "pneuma-store",
            "build-dependencies",
            "rusqlite as a build-dependency",
        ),
        ("pneuma-vault", "dependencies", "rusqlite as a dependency"),
        (
            "pneuma-vault",
            "dev-dependencies",
            "rusqlite as a dev-dependency",
        ),
        (
            "pneuma-recall",
            "build-dependencies",
            "rusqlite as a build-dependency",
        ),
        ("pneuma-synth", "dependencies", "rusqlite as a dependency"),
        (
            "pneuma-synth",
            "build-dependencies",
            "rusqlite as a build-dependency",
        ),
    ] {
        assert_eq!(
            sqlite_case(name, kind, exact, "0.43.0"),
            [format!("crates/{name}/Cargo.toml:0: {what}")],
            "{name} {kind}"
        );
    }
    // Another version, a requirement that is not exact, or without the
    // feature.
    let synth = "crates/pneuma-synth/Cargo.toml:0:";
    for (keys, version, what) in [
        (
            "version = \"=0.42\", features = [\"bundled\"]",
            "0.42.0",
            vec!["rusqlite at =0.42, not =0.43"],
        ),
        (
            "version = \"0.43\", features = [\"bundled\"]",
            "0.43.0",
            vec!["rusqlite at ^0.43, not =0.43"],
        ),
        (
            "version = \"=0.43\", features = [\"other\"]",
            "0.43.0",
            vec!["rusqlite without bundled"],
        ),
        (
            "features = [\"bundled\"]",
            "0.43.0",
            vec!["rusqlite at *, not =0.43"],
        ),
        (
            "version = \"0.43.0\"",
            "0.43.0",
            vec!["rusqlite at ^0.43.0, not =0.43", "rusqlite without bundled"],
        ),
    ] {
        let want: Vec<String> = what.iter().map(|w| format!("{synth} {w}")).collect();
        assert_eq!(
            sqlite_case("pneuma-synth", "dev-dependencies", keys, version),
            want,
            "{keys}"
        );
        let store = "crates/pneuma-store/Cargo.toml:0:";
        let want: Vec<String> = what.iter().map(|w| format!("{store} {w}")).collect();
        assert_eq!(
            sqlite_case("pneuma-store", "dependencies", keys, version),
            want,
            "the store: {keys}"
        );
    }
}

#[test]
fn s39_no_pure_crate_pulls_an_impure_crate_in_its_normal_tree() {
    let impure = DepPolicy::REPOSITORY.impure;
    let mut stand_ins: Vec<(&str, &str, String)> = impure
        .iter()
        .map(|&name| (name, "1.0.0", String::new()))
        .collect();
    stand_ins.push(("impure-all", "1.0.0", pulling(impure)));
    let stand_ins: Vec<(&str, &str, &str)> = stand_ins
        .iter()
        .map(|(n, v, s)| (*n, *v, s.as_str()))
        .collect();
    let through = stand_in("impure-all", "");
    let f = Fixture::empty();
    f.workspace(
        &[
            // Through another crate, and directly.
            (
                "pneuma-lattice",
                &section(
                    "dependencies",
                    &[through.clone(), stand_in("getrandom", "")],
                ),
            ),
            // As a dev- or build-dependency: not in the normal tree.
            (
                "pneuma-walks",
                &section("dev-dependencies", std::slice::from_ref(&through)),
            ),
            (
                "pneuma-codes",
                &section("build-dependencies", std::slice::from_ref(&through)),
            ),
            // A crate that is not pure may.
            ("pneuma-vault", &section("dependencies", &[through])),
        ],
        &stand_ins,
    );
    let mut want: Vec<String> = impure
        .iter()
        .map(|d| format!("crates/pneuma-lattice/Cargo.toml:0: {d} in its normal tree"))
        .collect();
    want.sort();
    assert_eq!(found(&f), want);
    // A banned crate named directly by a pure crate is found by both rules.
    let f = Fixture::empty();
    f.workspace(
        &[(
            "pneuma-depth",
            &section("dependencies", &[stand_in("tokio", "")]),
        )],
        &[("tokio", "1.0.0", "")],
    );
    assert_eq!(
        found(&f),
        [
            "crates/pneuma-depth/Cargo.toml:0: tokio as a dependency",
            "crates/pneuma-depth/Cargo.toml:0: tokio in its normal tree",
        ]
    );
}

#[test]
fn s40_metadata_the_rules_cannot_read_is_an_error() {
    let f = Fixture::empty();
    f.workspace(&[("pneuma-rules", "")], &[]);
    let cargo = CargoCommand::new(&f.root, &["--offline"]);
    let metadata = cargo.metadata().expect("metadata");
    let bad = ScanError::Cargo {
        command: "metadata",
    };
    assert_eq!(bad.code(), "cargo");
    // Without the dependency graph, as `--no-deps` gives it.
    let mut no_graph = metadata.clone();
    no_graph["resolve"] = serde_json::Value::Null;
    assert_eq!(deps(&no_graph, &DepPolicy::REPOSITORY), Err(bad.clone()));
    // Each part the rules read, missing or of the wrong type.
    for pointer in [
        "/workspace_root",
        "/workspace_members",
        "/workspace_members/0",
        "/packages",
        "/packages/0/id",
        "/packages/0/name",
        "/packages/0/manifest_path",
        "/packages/0/license",
        "/packages/0/dependencies",
        "/resolve/nodes",
        "/resolve/nodes/0/id",
        "/resolve/nodes/0/deps",
    ] {
        let mut broken = metadata.clone();
        *broken.pointer_mut(pointer).expect(pointer) = serde_json::json!(7);
        assert_eq!(
            deps(&broken, &DepPolicy::REPOSITORY),
            Err(bad.clone()),
            "{pointer}"
        );
    }
    // The parts of a dependency, in the manifest and the graph.
    let f = Fixture::empty();
    f.workspace(
        &[
            ("pneuma-rules", ""),
            (
                "pneuma-decide",
                &section("dependencies", &[member("pneuma-rules")]),
            ),
        ],
        &[],
    );
    let metadata = CargoCommand::new(&f.root, &["--offline"])
        .metadata()
        .expect("metadata");
    let decide = metadata["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .position(|p| p["name"] == "pneuma-decide")
        .expect("the crate");
    let node = metadata["resolve"]["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .position(|n| n["deps"].as_array().is_some_and(|d| !d.is_empty()))
        .expect("a node with a dependency");
    for pointer in [
        format!("/packages/{decide}/dependencies/0/kind"),
        format!("/packages/{decide}/dependencies/0/name"),
        format!("/packages/{decide}/dependencies/0/req"),
        format!("/packages/{decide}/dependencies/0/features"),
        format!("/resolve/nodes/{node}/deps/0/dep_kinds"),
        format!("/resolve/nodes/{node}/deps/0/dep_kinds/0/kind"),
        format!("/resolve/nodes/{node}/deps/0/pkg"),
    ] {
        let mut broken = metadata.clone();
        *broken.pointer_mut(&pointer).expect("the part") = serde_json::json!(7);
        assert_eq!(
            deps(&broken, &DepPolicy::REPOSITORY),
            Err(bad.clone()),
            "{pointer}"
        );
    }
    // A feature that is not a string, and kinds Cargo does not have.
    let features = format!("/packages/{decide}/dependencies/0/features");
    let mut broken = metadata.clone();
    *broken.pointer_mut(&features).expect("features") = serde_json::json!([7]);
    assert_eq!(deps(&broken, &DepPolicy::REPOSITORY), Err(bad.clone()));
    for pointer in [
        format!("/packages/{decide}/dependencies/0/kind"),
        format!("/resolve/nodes/{node}/deps/0/dep_kinds/0/kind"),
    ] {
        let mut broken = metadata.clone();
        *broken.pointer_mut(&pointer).expect("the kind") = serde_json::json!("other");
        assert_eq!(
            deps(&broken, &DepPolicy::REPOSITORY),
            Err(bad.clone()),
            "{pointer}"
        );
    }
    // Cargo that fails, on a manifest it cannot read, or cannot start, in
    // a folder that is not there.
    let broken = Fixture::empty();
    broken.write("Cargo.toml", b"[workspace\n");
    for root in [broken.root.clone(), broken.root.join("missing")] {
        let cargo = CargoCommand::new(&root, &["--offline"]);
        assert_eq!(cargo.metadata(), Err(bad.clone()));
        assert_eq!(
            cargo.tree("pneuma-rules"),
            Err(ScanError::Cargo { command: "tree" })
        );
    }
}

#[test]
fn s41_the_repository_keeps_the_rules() {
    let root = common::root();
    let metadata = CargoCommand::new(&root, &["--locked"])
        .metadata()
        .expect("cargo metadata on the repository");
    assert_eq!(
        deps(&metadata, &DepPolicy::REPOSITORY).expect("the rules read it"),
        Vec::new()
    );
    // The rules are foundation section 3.2's.
    let p = DepPolicy::REPOSITORY;
    assert_eq!(
        p.store,
        [
            "pneuma-evidence",
            "pneuma-coordinate",
            "pneuma-log",
            "pneuma-store",
        ]
    );
    assert_eq!(p.store_free, ["pneuma-rules"]);
    assert_eq!(p.similar, "pneuma-similar");
    assert_eq!(p.leaves, ["pneuma-synth"]);
    assert_eq!(p.banned, ["tokio", "rmcp", "reqwest", "hyper"]);
    assert_eq!(
        (
            p.sqlite.name,
            p.sqlite.owner,
            p.sqlite.user,
            p.sqlite.req,
            p.sqlite.feature
        ),
        (
            "rusqlite",
            "pneuma-store",
            "pneuma-synth",
            "=0.43",
            "bundled"
        )
    );
    // Each list is section 9.2's, entry by entry, so a misspelt or
    // changed entry fails here rather than dropping its rule.
    assert_eq!(
        p.deciders,
        [
            "pneuma-rules",
            "pneuma-decide",
            "pneuma-grade",
            "pneuma-state",
            "pneuma-place",
            "pneuma-capture",
            "pneuma-profile",
        ]
    );
    assert_eq!(
        p.pure,
        [
            "pneuma-lattice",
            "pneuma-walks",
            "pneuma-codes",
            "pneuma-depth",
            "pneuma-rules",
            "pneuma-profile",
            "pneuma-grade",
            "pneuma-match",
            "pneuma-place",
            "pneuma-decide",
            "pneuma-state",
            "pneuma-screen",
            "pneuma-similar",
        ]
    );
    // Foundation 3.2's four, CER's step's own, the banned crates, and the
    // system keychain's.
    assert_eq!(
        p.impure,
        [
            "rusqlite",
            "libsqlite3-sys",
            "pneuma-store",
            "getrandom",
            "tokio",
            "rmcp",
            "reqwest",
            "hyper",
            "axum",
            "security-framework",
        ]
    );
    assert_eq!(p.floats, ["pneuma-synth"]);
    // The owner's choice of licence (foundation 4.1).
    assert_eq!(p.licence, "Apache-2.0");
}

#[test]
fn s56_each_rule_removed_loses_its_own_finding_only() {
    let f = Fixture::empty();
    let deps_on = |lines: &[String]| section("dependencies", lines);
    f.workspace(
        &[
            ("pneuma-rules", &deps_on(&[stand_in("pneuma-evidence", "")])),
            ("pneuma-decide", &deps_on(&[member("pneuma-similar")])),
            ("pneuma-similar", ""),
            (
                "pneuma-recall",
                &section("dev-dependencies", &[member("pneuma-synth")]),
            ),
            ("pneuma-synth", ""),
            ("pneuma-idle", &deps_on(&[stand_in("tokio", "")])),
            ("pneuma-vault", &deps_on(&[stand_in("rusqlite", "")])),
            ("pneuma-lattice", &deps_on(&[stand_in("getrandom", "")])),
            ("pneuma-walks", ""),
        ],
        &[
            ("pneuma-evidence", "0.1.0", ""),
            ("tokio", "1.0.0", ""),
            ("rusqlite", "0.43.0", ""),
            ("getrandom", "0.4.3", ""),
        ],
    );
    licensed(&f, "pneuma-walks", "license = \"MIT\"");
    let metadata = CargoCommand::new(&f.root, &["--offline"])
        .metadata()
        .expect("metadata");
    let run = |policy: &DepPolicy| -> Vec<String> {
        deps(&metadata, policy)
            .expect("the rules read the metadata")
            .iter()
            .map(ToString::to_string)
            .collect()
    };
    let all = run(&DepPolicy::REPOSITORY);
    let at = |c: &str, what: &str| format!("crates/{c}/Cargo.toml:0: {what}");
    assert_eq!(
        all,
        [
            at("pneuma-decide", "pneuma-similar in its tree"),
            at("pneuma-idle", "tokio as a dependency"),
            at("pneuma-lattice", "getrandom in its normal tree"),
            at("pneuma-recall", "pneuma-synth as a dev-dependency"),
            at("pneuma-rules", "pneuma-evidence in its tree"),
            at("pneuma-vault", "rusqlite as a dependency"),
            at("pneuma-walks", "licence MIT, not Apache-2.0"),
        ]
    );
    let r = DepPolicy::REPOSITORY;
    let none = Sqlite {
        name: "",
        ..r.sqlite
    };
    for (removed, policy, gone) in [
        ("store", DepPolicy { store: &[], ..r }, 4),
        (
            "store_free",
            DepPolicy {
                store_free: &[],
                ..r
            },
            4,
        ),
        ("deciders", DepPolicy { deciders: &[], ..r }, 0),
        ("similar", DepPolicy { similar: "", ..r }, 0),
        ("leaves", DepPolicy { leaves: &[], ..r }, 3),
        ("banned", DepPolicy { banned: &[], ..r }, 1),
        ("sqlite", DepPolicy { sqlite: none, ..r }, 5),
        ("pure", DepPolicy { pure: &[], ..r }, 2),
        ("impure", DepPolicy { impure: &[], ..r }, 2),
        ("licence", DepPolicy { licence: "", ..r }, 6),
    ] {
        let mut want = all.clone();
        want.remove(gone);
        assert_eq!(run(&policy), want, "without {removed}");
    }
}

#[test]
fn s59_every_crate_declares_the_repository_s_licence() {
    let f = Fixture::empty();
    let names = [
        "pneuma-codes",
        "pneuma-depth",
        "pneuma-grade",
        "pneuma-lattice",
        "pneuma-profile",
        "pneuma-walks",
    ];
    let members: Vec<(&str, String)> = names
        .iter()
        .map(|n| {
            let sections = if *n == "pneuma-codes" {
                section("dependencies", &[stand_in("pneuma-evidence", "")])
            } else {
                String::new()
            };
            (*n, sections)
        })
        .collect();
    let members: Vec<(&str, &str)> = members.iter().map(|(n, s)| (*n, s.as_str())).collect();
    f.workspace(&members, &[("pneuma-evidence", "0.1.0", "")]);
    // The licence inherited from the workspace, as the repository's
    // crates take it, passes; so does the key written out, as the fixture
    // writes it for pneuma-codes.
    let list: Vec<String> = names.iter().map(|n| format!("\"crates/{n}\"")).collect();
    f.write(
        "Cargo.toml",
        format!(
            "[workspace]\nresolver = \"3\"\nmembers = [{}]\nexclude = [\"vendor\"]\n\n[workspace.package]\nlicense = \"Apache-2.0\"\n",
            list.join(", ")
        )
        .as_bytes(),
    );
    licensed(&f, "pneuma-depth", "license.workspace = true");
    // No licence key; another licence; Apache-2.0 offered beside another,
    // compared as written; a licence file in place of an expression.
    licensed(&f, "pneuma-grade", "");
    licensed(&f, "pneuma-lattice", "license = \"MIT\"");
    licensed(&f, "pneuma-profile", "license = \"MIT OR Apache-2.0\"");
    licensed(&f, "pneuma-walks", "license-file = \"LICENSE\"");
    f.write("crates/pneuma-walks/LICENSE", b"Terms.\n");
    // A crate outside the workspace is not checked.
    f.write(
        "vendor/pneuma-evidence/Cargo.toml",
        b"[package]\nname = \"pneuma-evidence\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    let metadata = CargoCommand::new(&f.root, &["--offline"])
        .metadata()
        .expect("metadata");
    let run = |policy: &DepPolicy| -> Vec<String> {
        deps(&metadata, policy)
            .expect("the rules read the metadata")
            .iter()
            .map(ToString::to_string)
            .collect()
    };
    let at = |c: &str, what: &str| format!("crates/{c}/Cargo.toml:0: {what}");
    assert_eq!(
        run(&DepPolicy::REPOSITORY),
        [
            at("pneuma-grade", "no licence, not Apache-2.0"),
            at("pneuma-lattice", "licence MIT, not Apache-2.0"),
            at(
                "pneuma-profile",
                "licence MIT OR Apache-2.0, not Apache-2.0"
            ),
            at("pneuma-walks", "no licence, not Apache-2.0"),
        ]
    );
    // Another policy's licence is the one compared.
    let mit = DepPolicy {
        licence: "MIT",
        ..DepPolicy::REPOSITORY
    };
    assert_eq!(
        run(&mit),
        [
            at("pneuma-codes", "licence Apache-2.0, not MIT"),
            at("pneuma-depth", "licence Apache-2.0, not MIT"),
            at("pneuma-grade", "no licence, not MIT"),
            at("pneuma-profile", "licence MIT OR Apache-2.0, not MIT"),
            at("pneuma-walks", "no licence, not MIT"),
        ]
    );
    // With no licence in the policy, no crate's is checked.
    let none = DepPolicy {
        licence: "",
        ..DepPolicy::REPOSITORY
    };
    assert_eq!(run(&none), Vec::<String>::new());
}
