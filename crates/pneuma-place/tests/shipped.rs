//! Section 7 of docs/contracts/place.md: in the foundation every shipped
//! call passes `Open::none()` (foundation 3.3). A shipped caller such as
//! `pneuma-decide`'s `Shipped::stored_default` takes the open set from its
//! own caller, so the guard reads the sources: no file under `crates/*/src/`
//! builds an `Open` other than by `Open::none()`, so whatever open set a
//! shipped call passes is `Open::none()` or a copy of it. A name the guard
//! cannot follow could hide a builder, so it also refuses every other name
//! for `Open`: a renamed import, a type alias, a qualified path, and an
//! `impl` for it, whose `Self::` would build one. Only `Open`'s own
//! definition, its struct and the `impl Open` block straight after it, is
//! exempt; the rest of the file that holds it is read like any other. Tests
//! build other open sets. Clippy refuses `Open::new` and `Open::parse` by
//! path besides, in every crate but `pneuma-walks`; the last test checks
//! that the `clippy.toml` files list them.
//!
//! The evidence store's four crates, copied from CER (Epic 43), are not
//! read: they sit below `pneuma-walks` and name no crate of the app, which
//! a test checks, so no open set can be built there. `pneuma-log` has an
//! enum variant of its own named `Open`.

// Reads the workspace's sources from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

/// The file that defines `Open`, from the repository's root.
const DEFINITION: &str = "crates/pneuma-walks/src/check.rs";

/// The evidence store's crates, which no guard here reads.
const STORE: [&str; 4] = [
    "pneuma-evidence",
    "pneuma-coordinate",
    "pneuma-log",
    "pneuma-store",
];

/// The app's crates under `crates/`, the store's left out.
fn app_crates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for krate in std::fs::read_dir(root().join("crates")).unwrap() {
        let path = krate.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if !STORE.contains(&name) {
            out.push(path);
        }
    }
    out
}

/// `Open`'s associated items that build nothing, or build the one open set
/// shipped code may pass.
const ALLOWED: [&str; 3] = ["none", "is_open", "always_open"];

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The identifier `text` starts with, empty if none.
fn ident(text: &str) -> &str {
    &text[..text.find(|c: char| !is_ident(c)).unwrap_or(text.len())]
}

/// `text` without the path written at its end and the whitespace before
/// that: `-> pneuma_walks::` gives `->`.
fn before_path(mut text: &str) -> &str {
    while let Some(rest) = text.strip_suffix("::") {
        text = rest.trim_end_matches(is_ident);
    }
    text.trim_end()
}

/// The last segment of the type an `impl` line implements, if the line
/// opens one: `Open` for `impl Wide for pneuma_walks::Open {`.
fn impl_type(line: &str) -> Option<&str> {
    let rest = line.trim_start();
    let rest = rest.strip_prefix("unsafe ").unwrap_or(rest);
    let rest = rest.strip_prefix("impl")?;
    if rest.starts_with(is_ident) {
        return None;
    }
    let header = rest.split('{').next().unwrap_or(rest);
    let header = header.split(" where").next().unwrap_or(header);
    let ty = match header.rfind(" for ") {
        Some(at) => &header[at + 5..],
        // `impl<T> Name<T>`: the generics after `impl` close first.
        None => {
            let mut depth = 0usize;
            let header = header.trim_start();
            let end = header
                .char_indices()
                .find(|&(_, c)| {
                    match c {
                        '<' => depth += 1,
                        '>' => depth = depth.saturating_sub(1),
                        _ => {}
                    }
                    depth == 0
                })
                .map_or(0, |(at, c)| at + c.len_utf8());
            if header.starts_with('<') {
                &header[end..]
            } else {
                header
            }
        }
    };
    let ty = ty.trim().trim_start_matches('&');
    let ty = match ty.strip_prefix('\'') {
        Some(rest) => rest.trim_start_matches(is_ident).trim_start(),
        None => ty,
    };
    let ty = ty.strip_prefix("mut ").unwrap_or(ty).trim_start();
    let path = &ty[..ty
        .find(|c: char| !(is_ident(c) || c == ':'))
        .unwrap_or(ty.len())];
    path.rsplit("::").next()
}

/// Whether a line declares a type alias of `Open`: `type Cats = Open;`.
fn is_alias(line: &str) -> bool {
    let Some(at) = line
        .match_indices("type")
        .map(|(at, _)| at)
        .find(|&at| !line[..at].ends_with(is_ident) && !line[at + 4..].starts_with(is_ident))
    else {
        return false;
    };
    let Some((_, value)) = line[at..].split_once('=') else {
        return false;
    };
    let value = value.trim().trim_end_matches(';').trim();
    value.rsplit("::").next() == Some("Open")
}

/// What follows each whole word `Open` in a line that could build an open
/// set or name `Open` otherwise: an item other than the allowed ones,
/// through `Open::` or a qualified `<...Open>::`; a rename, `Open as`; the
/// tuple constructor, called or passed as a function; a struct expression.
fn uses(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (at, _) in line.match_indices("Open") {
        let before = &line[..at];
        let after = &line[at + 4..];
        if before.ends_with(is_ident) || after.starts_with(is_ident) {
            continue;
        }
        let next = after.trim_start();
        if let Some(item) = after.strip_prefix("::") {
            if !ALLOWED.contains(&ident(item)) {
                out.push(format!("Open::{}", ident(item)));
            }
        } else if let Some(item) = after.strip_prefix(">::") {
            if !ALLOWED.contains(&ident(item)) {
                out.push(format!("Open>::{}", ident(item)));
            }
        } else if next
            .strip_prefix("as")
            .is_some_and(|r| r.starts_with(char::is_whitespace))
        {
            out.push("Open as ...".to_string());
        } else if next.starts_with('(') {
            out.push("Open(...)".to_string());
        } else if next.starts_with(')') && before_path(before).ends_with('(') {
            out.push("(Open)".to_string());
        } else if next.starts_with('{')
            && !before_path(before).ends_with("->")
            && impl_type(line).is_none()
        {
            out.push("Open { ... }".to_string());
        }
    }
    out
}

/// Each place in a file's text that builds an open set other than by
/// `Open::none()`, or names `Open` in a way the guard could not follow,
/// with its line number: `Open::new`, `Open::parse`, `Open::default` and
/// any later constructor alike.
fn builders(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if impl_type(line) == Some("Open") {
            out.push((i + 1, "impl ... Open".to_string()));
        }
        if is_alias(line) {
            out.push((i + 1, "type ... = Open".to_string()));
        }
        for what in uses(line) {
            out.push((i + 1, what));
        }
    }
    out
}

/// The lines of `Open`'s own definition, from 1 and inclusive: from
/// `pub struct Open(` to the `}` that closes the `impl Open {` straight
/// after it.
fn definition(text: &str) -> Option<(usize, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.starts_with("pub struct Open("))?;
    let block = start
        + 1
        + lines[start + 1..]
            .iter()
            .position(|l| !l.trim().is_empty())?;
    if lines[block] != "impl Open {" {
        return None;
    }
    let end = block + lines[block..].iter().position(|l| *l == "}")?;
    Some((start + 1, end + 1))
}

/// What the guard finds in the file at `path`, `Open`'s own definition
/// left out where `path` is the file that holds it.
fn findings(path: &Path, text: &str) -> Vec<(usize, String)> {
    let (first, last) = if path.ends_with(DEFINITION) {
        definition(text).unwrap()
    } else {
        (0, 0)
    };
    builders(text)
        .into_iter()
        .filter(|(line, _)| !(first..=last).contains(line))
        .collect()
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn shipped_code_builds_open_only_by_none() {
    let mut files = Vec::new();
    for krate in app_crates() {
        let src = krate.join("src");
        if src.is_dir() {
            rust_files(&src, &mut files);
        }
    }
    files.sort();
    for read in ["crates/pneuma-place/src/lib.rs", DEFINITION] {
        assert!(
            files.iter().any(|f| f.ends_with(read)),
            "the guard reads {read}"
        );
    }
    let mut found = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap();
        for (line, what) in findings(file, &text) {
            found.push(format!("{}:{line}: {what}", file.display()));
        }
    }
    assert!(
        found.is_empty(),
        "shipped code builds an open set:\n{}",
        found.join("\n")
    );
}

#[test]
fn the_guard_finds_a_planted_open_set() {
    let planted = "let a = Open::none();\n\
                   let b = pneuma_walks::Open::new([c]);\n\
                   let d = Open::parse([\"b12\"]).unwrap_or_default();\n\
                   if Open::always_open(c) && a.is_open(c) {}\n\
                   let e = Open::default(); let f = MyOpen::new();\n\
                   let g = <Open as Default>::default();\n\
                   use pneuma_walks::Open as Cats;\n\
                   use pneuma_walks::{Open as Set, Open};\n\
                   pub type Cats = Open;\n\
                   type Set = crate::Open;\n\
                   let h = <pneuma_walks::Open>::new(c);\n\
                   let i = <Open>::none();\n\
                   impl Wide for Open {\n\
                   impl<T> From<T> for pneuma_walks::Open {\n\
                   impl Open {\n\
                   let j = Open(set);\n\
                   let k = set.map(Open);\n\
                   let l = Open { 0: set };\n";
    let got = builders(planted);
    assert_eq!(
        got,
        [
            (2, "Open::new".to_string()),
            (3, "Open::parse".to_string()),
            (5, "Open::default".to_string()),
            (6, "Open as ...".to_string()),
            (7, "Open as ...".to_string()),
            (8, "Open as ...".to_string()),
            (9, "type ... = Open".to_string()),
            (10, "type ... = Open".to_string()),
            (11, "Open>::new".to_string()),
            (13, "impl ... Open".to_string()),
            (14, "impl ... Open".to_string()),
            (15, "impl ... Open".to_string()),
            (16, "Open(...)".to_string()),
            (17, "(Open)".to_string()),
            (18, "Open { ... }".to_string()),
        ]
    );
    // Where `Open` is a type, or an allowed item, the guard finds nothing.
    let clean = "let a = Open::none();\nOpen::is_open(&a, c);\n\
                 use pneuma_walks::Open;\npub use pneuma_walks::Open;\n\
                 pub fn b(open: &Open) -> Option<Open> {\n\
                 pub fn c() -> Open {\npub fn d() -> pneuma_walks::Open {\n\
                 fn e(open: Open) {}\nimpl From<Open> for Wide {\n\
                 type Pair = (Open, u8);\n/// Open pairs and trios are candidates.\n";
    assert_eq!(builders(clean), []);
}

#[test]
fn the_rest_of_the_definitions_file_is_read() {
    let text = std::fs::read_to_string(root().join(DEFINITION)).unwrap();
    let path = Path::new(DEFINITION);
    assert_eq!(findings(path, &text), []);
    // An open set built inside the walk checker, beside the definition.
    let at = text
        .lines()
        .position(|l| l.starts_with("pub fn check_walk<"))
        .unwrap();
    let mut lines: Vec<&str> = text.lines().collect();
    lines.insert(
        at + 1,
        "    let wider = Open::parse([\"b12\"]).unwrap_or_default();",
    );
    lines.insert(at + 2, "    let widest = Open(BTreeSet::new());");
    let planted = lines.join("\n");
    assert_eq!(
        findings(path, &planted),
        [
            (at + 2, "Open::parse".to_string()),
            (at + 3, "Open(...)".to_string()),
        ]
    );
    // The definition itself builds sets, so the exemption is what keeps it.
    let (first, last) = definition(&text).unwrap();
    assert!(builders(&text)
        .iter()
        .all(|(line, _)| (first..=last).contains(line)));
    assert!(!builders(&text).is_empty());
}

/// Clippy refuses `Open::new` and `Open::parse` however a path names
/// them, in every crate but `pneuma-walks`: each crate's own `clippy.toml`
/// lists them, or the workspace's, which a crate without one reads.
/// `pneuma-walks`' file cannot name the crate's own items, so it leaves
/// them out, and the guard above reads its sources.
#[test]
fn clippy_refuses_open_builders_outside_pneuma_walks() {
    let lists = |toml: &str| {
        ["new", "parse"]
            .iter()
            .all(|item| toml.contains(&format!("{{ path = \"pneuma_walks::Open::{item}\", ")))
    };
    let workspace = std::fs::read_to_string(root().join("clippy.toml")).unwrap();
    assert!(lists(&workspace), "the workspace's clippy.toml");
    let mut own = 0;
    for krate in app_crates() {
        let toml = krate.join("clippy.toml");
        if toml.is_file() {
            own += 1;
            let walks = toml.ends_with("pneuma-walks/clippy.toml");
            let text = std::fs::read_to_string(&toml).unwrap();
            assert_eq!(lists(&text), !walks, "{}", toml.display());
        }
    }
    assert!(own > 1, "the crates' own clippy.toml files are read");
}

#[test]
fn the_definition_is_where_the_guard_says() {
    let text = std::fs::read_to_string(root().join(DEFINITION)).unwrap();
    let (first, last) = definition(&text).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let held = lines[first - 1..last].join("\n");
    assert!(held.contains("pub fn none() -> Open"));
    // Nothing above the struct derives a way to read an open set from data.
    let attributes = lines[..first - 1]
        .iter()
        .rev()
        .take_while(|l| l.starts_with("#[") || l.starts_with("///"));
    for line in attributes {
        assert!(!line.contains("Deserialize"), "{line}");
    }
}

/// The store's crates, which the guards above leave out, can build no open
/// set: each is there, and none names an app crate as a dependency of any
/// kind, so `pneuma_walks` is not in reach of its code.
#[test]
fn the_store_s_crates_name_no_app_crate() {
    for name in STORE {
        let manifest = root().join("crates").join(name).join("Cargo.toml");
        let text = std::fs::read_to_string(&manifest).unwrap();
        let named: Vec<&str> = text
            .lines()
            .filter_map(|l| l.split_once('=').map(|(k, _)| k.trim()))
            .map(|k| k.trim_end_matches(".workspace"))
            .filter(|k| k.starts_with("pneuma-") && !STORE.contains(k))
            .collect();
        assert!(named.is_empty(), "{name} names {named:?}");
        assert!(!text.contains("pneuma-walks"), "{name}");
    }
    assert_eq!(
        app_crates().len() + STORE.len(),
        std::fs::read_dir(root().join("crates")).unwrap().count()
    );
}
