//! The purity check (`docs/contracts/scan.md`, section 10): the names a
//! pure crate's sources may not hold, the lints its root denies, its normal
//! tree as `cargo tree` lists it, and clippy refusing each planted use in a
//! fixture crate that carries a pure crate's own lint settings.

// Runs Cargo and clippy on fixture crates.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

mod common;

use std::process::Command;

use common::{stand_in, Fixture};
use pneuma_scan::{
    crate_root, levels, run_checks, source, tree, Cargo, CargoCommand, Check, DepPolicy, Input,
    Levels, ScanError, ADAPTER, FLOAT_GROUPS, FLOAT_LINT, FLOAT_LITERAL, FLOAT_TYPES, IMPURE_NAMES,
    LOOSENING, PURE_GROUPS, PURE_LINTS,
};

fn lines(findings: &[pneuma_scan::Finding]) -> Vec<String> {
    findings.iter().map(ToString::to_string).collect()
}

#[test]
fn s42_each_impure_name_fails_in_a_pure_crate_s_source() {
    for name in IMPURE_NAMES {
        for text in [
            format!("pub fn f() {{\n    let _ = {name}::x();\n}}\n"),
            format!("// A comment naming {name}.\n"),
            format!("const S: &str = \"{name}\";\n"),
        ] {
            let at = if text.starts_with("pub") { 2 } else { 1 };
            assert_eq!(
                lines(&source("crates/a/src/lib.rs", &text)),
                [format!("crates/a/src/lib.rs:{at}: {name}")],
                "{text}"
            );
        }
    }
    // Only whole names count.
    for text in [
        "Instantly, mystd::fs and std::fsx; SystemTimeout, UNIX_EPOCHS, instant.",
        "use std::{fmt, collections::BTreeMap};",
        "use std::{io}; let fs = 1; let thread = 2;",
        "std::fmt::Display",
    ] {
        assert!(source("a.rs", text).is_empty(), "{text}");
    }
    // The names are section 10.1's, each spelt as it stands there.
    assert_eq!(
        IMPURE_NAMES,
        [
            "std::fs",
            "std::net",
            "std::process",
            "std::thread",
            "SystemTime",
            "Instant",
            "UNIX_EPOCH",
        ]
    );
}

#[test]
fn s42_float_types_and_literals_fail_in_a_pure_crate_s_code() {
    // Each float literal Rust reads, and each float type the code names.
    for (text, found) in [
        ("let x = 2.5;", "float literal"),
        ("let x = 2.;", "float literal"),
        ("let x = (2., 1);", "float literal"),
        ("let x = 1_000.000_1;", "float literal"),
        ("let x = 1e3;", "float literal"),
        ("let x = 1E-3;", "float literal"),
        ("let x = 1.0e+10;", "float literal"),
        ("let x = 2f32;", "float literal"),
        ("let x = 2_f64;", "float literal"),
        ("let x = 0..2.5;", "float literal"),
        ("let x = [0; 2].map(|_| 2.0.max(1));", "float literal"),
        ("let x = 1u64 as f64;", "f64"),
        ("fn f(x: f32) {}", "f32"),
        ("let x = f64::from(1u8);", "f64"),
        ("let x = <f32>::MAX;", "f32"),
        ("let x = r#f64::MAX;", "f64"),
    ] {
        let text = format!("// Synthetic.\n{text}\n");
        assert_eq!(
            lines(&source("crates/a/src/lib.rs", &text)),
            [format!("crates/a/src/lib.rs:2: {found}")],
            "{text}"
        );
    }
    // Integers, ranges (to names that read as an exponent or a suffix
    // too), methods on integers, tuple indexes, and floats in comments
    // and strings pass.
    for text in [
        "let x = 2 + 0x1e3 + 0o17 + 0b1 + 1u8 + 255_u32 + 1_000;",
        "let x = 0..2; let y = 0..=n; let z = 1..;",
        "let x = 1.max(2); let y = 1.min_value; let z = 1._x;",
        "let x = t.0.1 + t.0 + t.10.0;",
        "let x = 0..e2; let y = 1..f32_max;",
        "// 2.5 and 1e3 as f64\n/* f32 */ let s = \"2.5 f64\";",
        "let s = r#\"1.5f32\"#; let c = '2';",
        "let f64s = 1; let x_f32 = 2; let f64_bits = 3;",
    ] {
        assert!(source("a.rs", text).is_empty(), "{text}");
    }
    // The types are section 10.1's.
    assert_eq!(FLOAT_TYPES, ["f32", "f64"]);
    assert_eq!(FLOAT_LITERAL, "float literal");
}

#[test]
fn s42_a_braced_import_of_an_impure_module_fails() {
    let text = "use std::{fs, io};\nuse std::{\n    io::Read,\n    thread,\n    net::TcpStream,\n};\nuse std::{process}\n";
    assert_eq!(
        lines(&source("a.rs", text)),
        [
            "a.rs:1: std::fs",
            "a.rs:4: std::thread",
            "a.rs:5: std::net",
            "a.rs:7: std::process",
        ]
    );
    // A braced import that also writes the module out is found once.
    assert_eq!(
        lines(&source("a.rs", "use std::{fs::File}; use ::std::fs;\n")),
        ["a.rs:1: std::fs"]
    );
}

#[test]
fn s43_a_pure_crate_s_root_denies_its_four_lints() {
    let all = "#![deny(\n    clippy::float_arithmetic,\n    clippy::disallowed_methods,\n    clippy::disallowed_types,\n    clippy::print_stderr\n)]\n";
    assert!(crate_root("lib.rs", all, &PURE_LINTS).is_empty());
    let split = "#![forbid(clippy::float_arithmetic)]\n#![deny(clippy::disallowed_methods, unused)]\n#![deny(clippy::disallowed_types)]\n#![forbid(clippy::print_stderr)]\n";
    assert!(crate_root("lib.rs", split, &PURE_LINTS).is_empty());
    let missing = |text: &str| -> Vec<String> {
        crate_root("lib.rs", text, &PURE_LINTS)
            .into_iter()
            .map(|f| f.what)
            .collect()
    };
    let every: Vec<String> = PURE_LINTS
        .iter()
        .map(|l| format!("does not deny {l}"))
        .collect();
    for text in [
        "",
        // Allowed, warned, outer, or in a comment or a string: none counts.
        "#![allow(clippy::float_arithmetic, clippy::disallowed_methods, clippy::disallowed_types)]\n",
        "#![warn(clippy::float_arithmetic, clippy::disallowed_methods, clippy::disallowed_types)]\n",
        "#[deny(clippy::float_arithmetic, clippy::disallowed_methods, clippy::disallowed_types)]\nfn f() {}\n",
        "// #![deny(clippy::float_arithmetic, clippy::disallowed_methods, clippy::disallowed_types)]\n",
        "const S: &str = \"#![deny(clippy::float_arithmetic, clippy::disallowed_methods, clippy::disallowed_types)]\";\n",
        "#![deny(float_arithmetic, disallowed_methods, disallowed_types)]\n",
        "#![deny(clippy:float_arithmetic, clippy:disallowed_methods, clippy:disallowed_types)]\n",
        // Another tool's lints of the same names.
        "#![deny(rustdoc::float_arithmetic, rustdoc::disallowed_methods, rustdoc::disallowed_types)]\n",
        // A deny that ends before a later allow.
        "#![no_std]\n#![deny(unsafe_code)]\n#![allow(clippy::float_arithmetic, clippy::disallowed_methods, clippy::disallowed_types)]\n",
        // Unclosed at the end.
        "#![deny",
        "#![deny(",
    ] {
        assert_eq!(missing(text), every, "{text}");
    }
    assert_eq!(
        missing(
            "#![deny(clippy::float_arithmetic, clippy::disallowed_types, clippy::print_stderr)]\n"
        ),
        ["does not deny clippy::disallowed_methods"]
    );
    assert_eq!(
        missing("#![deny(clippy::float_arithmetic, clippy::disallowed_methods, clippy::disallowed_types)]\n"),
        ["does not deny clippy::print_stderr"]
    );
    assert_eq!(
        lines(&crate_root(
            "crates/a/src/lib.rs",
            "#![deny(clippy::disallowed_methods, clippy::disallowed_types, clippy::print_stderr)]",
            &PURE_LINTS
        )),
        ["crates/a/src/lib.rs:0: does not deny clippy::float_arithmetic"]
    );
    // Any crate's root denies the float lint.
    assert!(crate_root(
        "main.rs",
        "#![deny(clippy::float_arithmetic)]",
        &[FLOAT_LINT]
    )
    .is_empty());
    assert_eq!(
        lines(&crate_root(
            "main.rs",
            "#![deny(clippy::disallowed_types)]",
            &[FLOAT_LINT]
        )),
        ["main.rs:0: does not deny clippy::float_arithmetic"]
    );
    assert!(crate_root("main.rs", "", &[]).is_empty());
    assert_eq!(
        PURE_LINTS,
        [
            FLOAT_LINT,
            "clippy::disallowed_methods",
            "clippy::disallowed_types",
            "clippy::print_stderr",
        ]
    );
}

#[test]
fn s57_a_lint_level_that_loosens_a_pure_crate_s_lints_fails() {
    let found = |text: &str, rule| lines(&levels("a.rs", text, rule));
    let names: Vec<&str> = PURE_LINTS.iter().chain(&PURE_GROUPS).copied().collect();
    for level in LOOSENING {
        for lint in &names {
            let upper = lint.to_ascii_uppercase();
            let spaced = lint.replace("::", " :: ");
            for text in [
                format!("#![{level}({lint})]\n"),
                format!("#[{level}({lint})]\nfn f() {{}}\n"),
                format!("#[{level}(dead_code, {upper})]\nfn f() {{}}\n"),
                format!("#[{level}({spaced})]\nfn f() {{}}\n"),
                format!("#![cfg_attr(test, {level}({lint}))]\n"),
                format!("#![cfg_attr(all(), {level}(unused, {lint}, reason = \"x\"))]\n"),
                format!("mod m {{\n    #![{level}({lint})]\n}}\n"),
            ] {
                let at = if text.starts_with("mod") { 2 } else { 1 };
                assert_eq!(
                    found(&text, Levels::Pure),
                    [format!("a.rs:{at}: {level}({lint})")],
                    "{text}"
                );
            }
        }
    }
    // A lint on a later line of a long attribute is found at its line.
    assert_eq!(
        found(
            "#[allow(\n    dead_code,\n    clippy::print_stderr,\n)]\nfn f() {}\n",
            Levels::Pure
        ),
        ["a.rs:3: allow(clippy::print_stderr)"]
    );
    // Other lints, denying levels, comments, strings, calls and another
    // tool's lints of the same names pass.
    for text in [
        "#![allow(dead_code, clippy::too_many_lines, clippy::pedantic)]\n",
        "#![deny(clippy::float_arithmetic)]\n#![forbid(warnings)]\n",
        "// #[allow(clippy::float_arithmetic)]\n/* #![allow(warnings)] */\n",
        "#[doc = \"allow(clippy::float_arithmetic)\"]\nfn f() {}\n",
        "fn allow(_: u8) {}\nfn g() { allow(warnings); warn(clippy); }\n",
        "#[allow(rustdoc::all, rustdoc::float_arithmetic)]\nfn f() {}\n",
        "#[cfg(feature = \"warn\")]\nfn f() {}\n",
        "let lints = [allow(clippy::float_arithmetic)];\n",
        "let lints = vec![warn(clippy::print_stderr)];\n",
    ] {
        assert!(found(text, Levels::Pure).is_empty(), "{text}");
    }
    // A list's items are split at the commas outside brackets: a lint
    // inside a bracketed item is not one the level names.
    assert_eq!(
        found(
            "#![allow(tool(x, clippy::float_arithmetic, y), clippy::print_stderr)]\n",
            Levels::Pure
        ),
        ["a.rs:1: allow(clippy::print_stderr)"]
    );
    // The adapter may allow its lints with a reason that is not blank.
    let adapter = |text: &str| found(text, Levels::Adapter);
    for text in [
        "#[allow(clippy::float_arithmetic, reason = \"the model's weights are floats\")]\n",
        "#![expect(clippy::disallowed_methods, clippy::disallowed_types, reason = \"reads the model's file\")]\n",
        "#[allow(reason = r#\"the model's \"floats\"\"#, clippy::float_arithmetic)]\n",
        "#[allow(clippy::cast_lossless)]\n",
    ] {
        assert!(adapter(text).is_empty(), "{text}");
    }
    for (text, what) in [
        (
            "#[allow(clippy::float_arithmetic)]\n",
            "allow(clippy::float_arithmetic) without a reason",
        ),
        (
            "#[expect(clippy::print_stderr, reason = \"\")]\n",
            "expect(clippy::print_stderr) without a reason",
        ),
        (
            "#[allow(clippy::disallowed_types, reason = \"  \")]\n",
            "allow(clippy::disallowed_types) without a reason",
        ),
        (
            "#[allow(clippy::float_arithmetic, reasons = \"x\")]\n",
            "allow(clippy::float_arithmetic) without a reason",
        ),
        (
            "#[warn(clippy::float_arithmetic, reason = \"x\")]\n",
            "warn(clippy::float_arithmetic)",
        ),
        (
            "#[allow(clippy::all, reason = \"x\")]\n",
            "allow(clippy::all)",
        ),
        ("#[allow(warnings, reason = \"x\")]\n", "allow(warnings)"),
    ] {
        assert_eq!(adapter(text), [format!("a.rs:1: {what}")], "{text}");
    }
    // Every other crate keeps the float lint denied, through its groups too.
    for lint in [FLOAT_LINT, "clippy::restriction", "warnings", "clippy"] {
        let text = format!("#[expect({lint}, reason = \"x\")]\nfn f() {{}}\n");
        assert_eq!(
            found(&text, Levels::Floats),
            [format!("a.rs:1: expect({lint})")]
        );
    }
    let text = "#![allow(clippy::all, clippy::style, clippy::disallowed_methods)]\n";
    assert!(found(text, Levels::Floats).is_empty());
    // The lists are section 10.2's.
    assert_eq!(LOOSENING, ["allow", "expect", "warn"]);
    assert_eq!(
        PURE_GROUPS,
        [
            "clippy::all",
            "clippy::style",
            "clippy::restriction",
            "warnings",
            "clippy",
        ]
    );
    assert_eq!(FLOAT_GROUPS, ["clippy::restriction", "warnings", "clippy"]);
}

#[test]
fn s57_a_run_reads_the_lint_levels_of_every_crate_s_sources() {
    let f = Fixture::empty();
    let roots = "#![deny(clippy::float_arithmetic, clippy::disallowed_methods, clippy::disallowed_types, clippy::print_stderr)]\n";
    f.workspace(
        &[
            ("pneuma-lattice", ""),
            ("pneuma-similar", ""),
            ("pneuma-vault", ""),
            ("pneuma-synth", ""),
        ],
        &[],
    );
    for c in ["pneuma-lattice", "pneuma-similar"] {
        f.write(&format!("crates/{c}/clippy.toml"), b"");
        f.write(&format!("crates/{c}/src/lib.rs"), roots.as_bytes());
    }
    let float = b"#![allow(clippy::float_arithmetic)]\n";
    f.write("crates/pneuma-lattice/src/half.rs", float);
    f.write("crates/pneuma-similar/src/adapter/model.rs", float);
    f.write(
        "crates/pneuma-similar/src/adapter.rs",
        b"#![allow(clippy::float_arithmetic, reason = \"weights\")]\n",
    );
    f.write(
        "crates/pneuma-vault/src/lib.rs",
        b"#![deny(clippy::float_arithmetic)]\n#![cfg_attr(test, allow(warnings))]\n",
    );
    // Not read: the synthetic data crate, and tests.
    f.write("crates/pneuma-synth/src/lib.rs", float);
    f.write("crates/pneuma-lattice/tests/t.rs", float);
    f.write("crates/pneuma-vault/tests/t.rs", float);
    let input = Input {
        root: &f.root,
        messages: None,
        cargo: None,
    };
    assert_eq!(
        lines(&run_checks(&[Check::Purity], input).expect("a run")),
        [
            "crates/pneuma-lattice/src/half.rs:1: allow(clippy::float_arithmetic)",
            "crates/pneuma-similar/src/adapter/model.rs:1: allow(clippy::float_arithmetic) without a reason",
            "crates/pneuma-vault/src/lib.rs:2: allow(warnings)",
        ]
    );
}

#[test]
fn s44_cargo_tree_lists_an_impure_crate_in_a_pure_crate_s_normal_tree() {
    let f = Fixture::empty();
    let lattice = format!(
        "[dependencies]\n{}\n[dev-dependencies]\n{}\n",
        stand_in("helper", ""),
        stand_in("rusqlite", "")
    );
    f.workspace(
        &[("pneuma-lattice", &lattice), ("pneuma-walks", "")],
        &[
            (
                "helper",
                "1.0.0",
                "[dependencies]\ntokio = { path = \"../tokio\" }\n",
            ),
            ("tokio", "1.0.0", ""),
            ("rusqlite", "0.43.0", ""),
        ],
    );
    let cargo = CargoCommand::new(&f.root, &["--offline"]);
    let manifest = "crates/pneuma-lattice/Cargo.toml";
    let output = cargo.tree("pneuma-lattice").expect("cargo tree");
    assert_eq!(
        lines(&tree(manifest, "pneuma-lattice", &output, &DepPolicy::REPOSITORY).expect("a tree")),
        ["crates/pneuma-lattice/Cargo.toml:0: tokio in cargo tree -e normal"]
    );
    let output = cargo.tree("pneuma-walks").expect("cargo tree");
    assert!(tree("x", "pneuma-walks", &output, &DepPolicy::REPOSITORY)
        .expect("a tree")
        .is_empty());
    // The first word of each line names the crate, as CER's step greps it.
    let listed = "pneuma-walks v0.1.0 (/x)\nserde v1.0.0\ngetrandom v0.4.3 (*)\ntokio-util v1.0.0\nlibsqlite3-sys v0.1.0\n";
    assert_eq!(
        lines(&tree("m", "pneuma-walks", listed, &DepPolicy::REPOSITORY).expect("a tree")),
        [
            "m:0: getrandom in cargo tree -e normal",
            "m:0: libsqlite3-sys in cargo tree -e normal",
        ]
    );
    // A tree that does not list the crate itself, as an empty one.
    for output in ["", "serde v1.0.0\n", "pneuma-walksx v0.1.0\n"] {
        assert_eq!(
            tree("m", "pneuma-walks", output, &DepPolicy::REPOSITORY),
            Err(ScanError::Cargo { command: "tree" })
        );
    }
}

/// The inner attributes at the head of a crate's root, as written.
fn inner_attributes(root: &str) -> String {
    let mut out = String::new();
    let mut rest = root;
    while let Some(at) = rest.find("#![") {
        let mut depth = 0;
        let mut end = rest.len();
        for (i, c) in rest[at..].char_indices() {
            match c {
                '[' => depth += 1,
                ']' => {
                    depth -= 1;
                    if depth == 0 {
                        end = at + i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        out.push_str(&rest[at..end]);
        out.push('\n');
        rest = &rest[end..];
    }
    out
}

/// The planted uses, one per line: what each is, and its code.
const PLANTS: [(&str, &str); 18] = [
    (
        "HashMap",
        "pub fn map() -> usize { std::collections::HashMap::<u8, u8>::new().len() }",
    ),
    (
        "HashSet",
        "pub fn set() -> usize { std::collections::HashSet::<u8>::new().len() }",
    ),
    ("float arithmetic", "pub fn half(x: f64) -> f64 { x / 2.0 }"),
    (
        "float method",
        "pub fn bits(x: u32) -> u32 { f64::from(x).log2().ceil() as u32 }",
    ),
    ("float cast", "pub fn cast(x: u32) -> f32 { x as f32 }"),
    (
        "file",
        "pub fn file() -> bool { std::fs::metadata(\"x\").is_ok() }",
    ),
    (
        "network",
        "pub fn net() -> bool { std::net::TcpStream::connect(\"127.0.0.1:9\").is_ok() }",
    ),
    (
        "process",
        "pub fn run() -> bool { std::process::Command::new(\"x\").status().is_ok() }",
    ),
    (
        "thread",
        "pub fn thread() { let _ = std::thread::spawn(|| ()); }",
    ),
    (
        "wall clock",
        "pub fn now() -> bool { std::time::SystemTime::now() > std::time::UNIX_EPOCH }",
    ),
    (
        "monotonic clock",
        "pub fn tick() -> std::time::Instant { std::time::Instant::now() }",
    ),
    (
        "environment",
        "pub fn env() -> bool { std::env::var(\"X\").is_ok() }",
    ),
    (
        "working folder",
        "pub fn here() -> bool { std::env::current_dir().is_ok() }",
    ),
    (
        "arguments",
        "pub fn args() -> usize { std::env::args().count() }",
    ),
    (
        "standard input",
        "pub fn input() -> usize { let mut s = String::new(); std::io::stdin().read_line(&mut s).unwrap_or(0) }",
    ),
    (
        "standard output",
        "pub fn out() { use std::io::Write; let _ = writeln!(std::io::stdout(), \"x\"); }",
    ),
    ("standard error", "pub fn err() { eprintln!(\"x\"); }"),
    (
        "hash seed",
        "pub fn seed() -> u64 { use std::hash::BuildHasher; std::hash::RandomState::new().hash_one(1u8) }",
    ),
];

/// The line of the plant named `what` under `attributes`.
fn plant_line(attributes: &str, what: &str) -> u32 {
    let k = PLANTS
        .iter()
        .position(|(w, _)| *w == what)
        .expect("a plant of that name");
    plant_lines(attributes)[k]
}

/// A fixture crate holding the plants under `attributes`, with
/// `clippy_toml` if given: the lines clippy refuses, and whether it passed.
fn clippy(attributes: &str, clippy_toml: Option<&str>) -> (bool, Vec<u32>) {
    let f = Fixture::empty();
    f.write(
        "Cargo.toml",
        b"[package]\nname = \"pure-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n\n[workspace]\n",
    );
    // Clippy reads the nearest clippy.toml, looking up from the crate, and
    // the fixture lies inside the repository: an empty one stands for none,
    // so the repository's own settings never reach the fixture.
    f.write("clippy.toml", clippy_toml.unwrap_or("").as_bytes());
    let mut lib = attributes.to_owned();
    for (_, code) in PLANTS {
        lib.push_str(code);
        lib.push('\n');
    }
    f.write("src/lib.rs", lib.as_bytes());
    // Each fixture builds in its own folder: fixture crates share a name
    // and a path relative to their workspace, so in a shared folder Cargo
    // would take one for another and replay its diagnostics.
    let target = f.root.join("target");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .args([
            "clippy",
            "--offline",
            "--quiet",
            "--message-format",
            "short",
            // Read as plain text, whatever colour the caller asks for.
            "--color",
            "never",
        ])
        .current_dir(&f.root)
        .env("CARGO_TARGET_DIR", target)
        // Only the fixture's own settings decide.
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("CARGO_BUILD_RUSTFLAGS")
        .env_remove("RUSTC_WRAPPER")
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .env_remove("CLIPPY_CONF_DIR")
        .output()
        .expect("cargo clippy runs: the purity tests need clippy");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let refused = stderr
        .lines()
        .filter_map(|l| {
            l.strip_prefix("src/lib.rs:")
                .or_else(|| l.strip_prefix(r"src\lib.rs:"))
        })
        .filter(|l| l.contains(": error: "))
        .filter_map(|l| l.split(':').next()?.parse().ok())
        .collect();
    (out.status.success(), refused)
}

/// The line of each plant under `attributes`.
fn plant_lines(attributes: &str) -> Vec<u32> {
    let first = u32::try_from(attributes.lines().count()).expect("a few lines") + 1;
    (first..).take(PLANTS.len()).collect()
}

#[test]
fn s45_clippy_refuses_each_plant_under_every_pure_crate_s_settings() {
    let root = common::root();
    let mut checked = 0;
    for name in DepPolicy::REPOSITORY.pure {
        let dir = root.join("crates").join(name);
        if !dir.join("Cargo.toml").exists() {
            continue;
        }
        let lib = std::fs::read_to_string(dir.join("src/lib.rs")).expect("the crate's root");
        let toml = std::fs::read_to_string(dir.join("clippy.toml")).expect("its clippy.toml");
        let attributes = inner_attributes(&lib);
        let (passed, refused) = clippy(&attributes, Some(&toml));
        assert!(!passed, "{name}: clippy passed the plants");
        for ((what, _), line) in PLANTS.iter().zip(plant_lines(&attributes)) {
            assert!(refused.contains(&line), "{name}: the {what} plant passed");
        }
        checked += 1;
    }
    assert!(checked >= 4, "the four spike crates are pure");
}

#[test]
fn s45_without_the_settings_the_plants_pass() {
    let root = common::root();
    let dir = root.join("crates/pneuma-lattice");
    let lib = std::fs::read_to_string(dir.join("src/lib.rs")).expect("the crate's root");
    let toml = std::fs::read_to_string(dir.join("clippy.toml")).expect("its clippy.toml");
    let attributes = inner_attributes(&lib);
    // Without the crate's clippy.toml, only the root's own lints refuse:
    // float arithmetic and writing to standard error.
    let (_, refused) = clippy(&attributes, None);
    assert_eq!(
        refused,
        [
            plant_line(&attributes, "float arithmetic"),
            plant_line(&attributes, "standard error")
        ]
    );
    // Without the root's attributes, clippy only warns, and passes.
    let (passed, refused) = clippy("", Some(&toml));
    assert!(passed && refused.is_empty());
}

#[test]
fn s46_a_run_reads_only_the_crates_present() {
    let f = Fixture::empty();
    let roots = "#![deny(clippy::float_arithmetic, clippy::disallowed_methods, clippy::disallowed_types, clippy::print_stderr)]\n";
    f.workspace(
        &[
            ("pneuma-lattice", ""),
            ("pneuma-walks", ""),
            ("pneuma-similar", ""),
            ("pneuma-vault", ""),
        ],
        &[],
    );
    for c in ["pneuma-lattice", "pneuma-walks", "pneuma-similar"] {
        f.write(&format!("crates/{c}/clippy.toml"), b"");
        f.write(&format!("crates/{c}/src/lib.rs"), roots.as_bytes());
    }
    // A pure crate's module, its root without one lint, a crate without a
    // clippy.toml or a root.
    f.write("crates/pneuma-lattice/src/clock.rs", b"// SystemTime\n");
    f.write(
        "crates/pneuma-walks/src/lib.rs",
        b"#![deny(clippy::disallowed_methods, clippy::disallowed_types, clippy::print_stderr)]\n",
    );
    std::fs::remove_file(f.root.join("crates/pneuma-walks/clippy.toml")).expect("removed");
    f.write("crates/pneuma-codes/Cargo.toml", b"[package]\n");
    // Not read: a test of a pure crate, the similarity crate's adapter, a
    // crate that is not pure, and a file that is not Rust.
    f.write("crates/pneuma-lattice/tests/t.rs", b"use std::fs;\n");
    f.write("crates/pneuma-similar/src/adapter.rs", b"use std::fs;\n");
    f.write(
        "crates/pneuma-similar/src/adapter/model.rs",
        b"use std::fs;\n",
    );
    f.write("crates/pneuma-vault/src/lib.rs", b"use std::fs;\n");
    f.write("crates/pneuma-lattice/src/notes.md", b"std::fs\n");
    // But the similarity crate outside its adapter is.
    f.write("crates/pneuma-similar/src/adapters.rs", b"use std::fs;\n");
    // Every other crate's roots deny the float lint, but the synthetic
    // data crate's; a folder without a manifest is not a crate.
    f.write(
        "crates/pneuma-vault/src/main.rs",
        b"#![deny(clippy::float_arithmetic)]\nfn main() {}\n",
    );
    f.write("crates/pneuma-vault/src/bin/tool.rs", b"fn main() {}\n");
    f.write("crates/pneuma-vault/tests/t.rs", b"\n");
    f.write("crates/pneuma-synth/Cargo.toml", b"[package]\n");
    f.write("crates/pneuma-synth/src/lib.rs", b"\n");
    f.write("crates/pneuma-nothing/src/lib.rs", b"\n");
    f.write("crates/pneuma-vault/nested/Cargo.toml", b"[package]\n");
    f.write("crates/pneuma-vault/nested/src/lib.rs", b"\n");
    let input = Input {
        root: &f.root,
        messages: None,
        cargo: None,
    };
    let found = lines(&run_checks(&[Check::Purity], input).expect("a run"));
    assert_eq!(
        found,
        [
            "crates/pneuma-lattice/src/clock.rs:1: SystemTime",
            "crates/pneuma-similar/src/adapters.rs:1: std::fs",
            "crates/pneuma-vault/src/lib.rs:0: does not deny clippy::float_arithmetic",
            "crates/pneuma-walks/src/lib.rs:0: does not deny clippy::float_arithmetic",
            "crates/pneuma-codes/clippy.toml:0: missing",
            "crates/pneuma-codes/src/lib.rs:0: missing",
            "crates/pneuma-walks/clippy.toml:0: missing",
        ]
    );
    assert_eq!(ADAPTER, "crates/pneuma-similar/src/adapter");
}

#[test]
fn s46_a_run_reads_each_pure_crate_s_tree() {
    let f = Fixture::empty();
    let roots = "#![deny(clippy::float_arithmetic, clippy::disallowed_methods, clippy::disallowed_types, clippy::print_stderr)]\n";
    f.workspace(
        &[
            (
                "pneuma-lattice",
                &format!("[dependencies]\n{}\n", stand_in("getrandom", "")),
            ),
            (
                "pneuma-vault",
                &format!("[dependencies]\n{}\n", stand_in("getrandom", "")),
            ),
        ],
        &[("getrandom", "0.4.3", "")],
    );
    f.write("crates/pneuma-lattice/clippy.toml", b"");
    f.write("crates/pneuma-lattice/src/lib.rs", roots.as_bytes());
    f.write(
        "crates/pneuma-vault/src/lib.rs",
        b"#![deny(clippy::float_arithmetic)]\n",
    );
    let cargo = CargoCommand::new(&f.root, &["--offline"]);
    let input = Input {
        root: &f.root,
        messages: None,
        cargo: Some(&cargo),
    };
    assert_eq!(
        lines(&run_checks(&[Check::Purity], input).expect("a run")),
        ["crates/pneuma-lattice/Cargo.toml:0: getrandom in cargo tree -e normal"]
    );
}

#[test]
fn s46_the_repository_is_pure() {
    let root = common::root();
    let cargo = CargoCommand::new(&root, &["--locked"]);
    let input = Input {
        root: &root,
        messages: None,
        cargo: Some(&cargo),
    };
    assert_eq!(
        lines(&run_checks(&[Check::Purity], input).expect("the repository's run")),
        Vec::<String>::new()
    );
}
