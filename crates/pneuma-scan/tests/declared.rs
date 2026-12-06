//! The declared-name readers (`docs/contracts/scan.md`, section 3.2): which
//! spans of a file name something, by file kind. Fixture names are made-up
//! words.

use pneuma_scan::declared;

/// The declared names of `text` at `path`, as text.
fn names(path: &str, text: &str) -> Vec<String> {
    declared(path, text)
        .into_iter()
        .map(|r| text[r].to_owned())
        .collect()
}

#[test]
fn s15_markdown_headings_outside_fences() {
    let text = "# One\n\nText # not a heading\n  ## Two ##\n#Not\n####### Seven\n    # Indented code\n```\n# In a fence\n```\n~~~~\n# In a tilde fence\n~~~\n```\n~~~~\n### Three\n#\n";
    assert_eq!(names("a.md", text), [" One", " Two ##", " Three", ""]);
    // An unclosed fence runs to the end.
    assert_eq!(names("a.md", "```\n# Hidden\n"), Vec::<String>::new());
    // A fence closes only on its own marker, at least as long.
    let text = "````\n```\n# Still in\n````\n# Out\n";
    assert_eq!(names("a.md", text), [" Out"]);
    // A closing marker indented four spaces is code, not a close.
    let text = "```\n    ```\n# Hidden\n```\n# Out\n";
    assert_eq!(names("a.md", text), [" Out"]);
    // Neither an opening marker indented four spaces nor a run of fewer
    // than three opens a fence.
    for first in ["    ```", "`x` text", "~~ x"] {
        let text = format!("{first}\n# Shown\n");
        assert_eq!(names("a.md", &text), [" Shown"], "{first:?}");
    }
}

#[test]
fn s15_json_keys() {
    let text = r#"{"alpha": 1, "b\"eta" : {"gamma":[ "delta", {"eps": "x:y"} ]}, "zeta"
: "kappa:"}"#;
    assert_eq!(
        names("a.json", text),
        ["alpha", r#"b\"eta"#, "gamma", "eps", "zeta"]
    );
    assert_eq!(names("a.json", r#"{"open": "unclosed"#), ["open"]);
    assert_eq!(names("a.json", r#"["x" , "y"]"#), Vec::<String>::new());
    assert_eq!(names("a.json", r#"{"k": "v""#), ["k"]);
    assert_eq!(names("a.json", "{\"\u{e9}t\u{e9}\": 1}"), ["\u{e9}t\u{e9}"]);
}

#[test]
fn s15_toml_keys() {
    let text = r#"
# comment = no
top = 1
"quoted key" = 'v' # x = y
'lit' = """multi
line = no
"""
dotted . part."q" = 2
[table.sub]
inner = [1, 2,
  # inside = no
  { k1 = 3, k2 = "s" },
]
[[array]]
x = { a = { b = 1 } }
date = 1979-05-27T07:32:00Z
s = '''x = y''''
after = true
"#;
    assert_eq!(
        names("a.toml", text),
        [
            "top",
            "\"quoted key\"",
            "'lit'",
            "dotted",
            "part",
            "\"q\"",
            "table",
            "sub",
            "inner",
            "k1",
            "k2",
            "array",
            "x",
            "a",
            "b",
            "date",
            "s",
            "after"
        ]
    );
}

#[test]
fn s15_toml_with_errors_declares_what_its_parser_recovers() {
    let text = "good = 1\nbad line here\n[open\nk = = 2\nx = \"unclosed\nlast = 2\n";
    assert_eq!(names("a.toml", text), ["good"]);
    assert_eq!(names("a.toml", "= 1\n"), Vec::<String>::new());
}

#[test]
fn s15_rust_items_fields_and_variants() {
    let text = r##"
//! fn not_this() {}
/* struct NotThis; /* nested */ fn nor_this() {} */
pub(crate) fn alpha<'a>(x: &'a str, y: &'static str) -> &'a str { let beta = 'c'; let _ = ['\'', '\u{e9}', 'é']; x }
const fn gamma() {}
const _: () = ();
static mut DELTA: u8 = 0;
pub struct Eps<T: Into<Vec<u8>>> where T: Clone {
    #[allow(dead_code)]
    pub(crate) zeta: Box<dyn Fn(u8) -> Vec<T>>,
    eta: BTreeMap<u8, (u8, u8)>,
}
struct Tuple(u8, u8);
enum Theta {
    #[default]
    Iota,
    Kappa(u8, Vec<u8>),
    Lambda { mu: u8, nu: [u8; 2] },
    Xi = 3,
}
union Omicron { pi: u8 }
trait Rho { type Sigma; fn tau(&self); }
mod upsilon {}
macro_rules! phi { () => {}; }
fn main() {
    let s = "struct NotThis { field: u8 }";
    let r = r#"enum NorThis { A }"#;
    let b = b"fn none() {}";
    let v = Eps { zeta: 1, eta: 2 };
    let f: fn(u8) -> u8 = g;
}
type Chi = u8;
"##;
    assert_eq!(
        names("a.rs", text),
        [
            "alpha", "gamma", "DELTA", "Eps", "zeta", "eta", "Tuple", "Theta", "Iota", "Kappa",
            "Lambda", "mu", "nu", "Xi", "Omicron", "pi", "Rho", "Sigma", "tau", "upsilon", "phi",
            "main", "Chi"
        ]
    );
}

#[test]
fn s15_rust_text_it_cannot_read_declares_what_it_found() {
    assert_eq!(names("a.rs", "struct Open {\n    a: u8,\n"), ["Open", "a"]);
    assert_eq!(names("a.rs", "fn"), Vec::<String>::new());
    assert_eq!(names("a.rs", "struct"), Vec::<String>::new());
    assert_eq!(names("a.rs", "macro_rules! "), Vec::<String>::new());
    assert_eq!(names("a.rs", "\"unclosed fn x"), Vec::<String>::new());
    assert_eq!(names("a.rs", "r#\"unclosed fn x"), Vec::<String>::new());
    assert_eq!(names("a.rs", "/* unclosed fn x"), Vec::<String>::new());
    assert_eq!(names("a.rs", "enum E { A = 1 << 2, B }"), ["E", "A", "B"]);
    // A parameter that happens to be called so is not a macro.
    assert_eq!(names("a.rs", "fn f(macro_rules: u8) {}"), ["f"]);
    // A raw string ends at its own closing quote and hashes, and no
    // earlier or later.
    assert_eq!(
        names("a.rs", r##"r#"x" enum Hidden {}"# struct Shown;"##),
        ["Shown"]
    );
    assert_eq!(names("a.rs", r#"r"a"struct S;"#), ["S"]);
    // A number runs on through letters, dots and underscores, as a suffix
    // or a fraction does: one token.
    for number in ["1type", "1.type", "1_type"] {
        let text = format!("x = {number} Y;");
        assert_eq!(names("a.rs", &text), Vec::<String>::new(), "{number}");
    }
    // Strings, characters and lifetimes end where Rust ends them, so the
    // item after each is read.
    for before in [
        r#""a \" fn hidden() {}""#,
        r"'\''",
        r"'\u{e9}'",
        "'c'",
        "<'a>()",
    ] {
        let text = format!("x = {before} fn y() {{}}");
        assert_eq!(names("a.rs", &text), ["y"], "{before}");
    }
    // A lifetime's whole name is one token, whatever its tail spells.
    assert_eq!(names("a.rs", "x = &'xfn y;"), Vec::<String>::new());
    // Generics: parentheses, arrows, semicolons and braces inside angle
    // brackets are not the body.
    let text = "struct S<F: Fn(u8) -> u8, T = [u8; { 1 }]> { f: F }";
    assert_eq!(names("a.rs", text), ["S", "f"]);
    // A field type's own commas and paths declare nothing; a member that
    // is not a name and a colon is no field.
    let text = "struct S { a: HashMap<u8, std::string::String>, b c, #: u8 }";
    assert_eq!(names("a.rs", text), ["S", "a"]);
    // A tuple or unit struct has no body to read.
    let text = "struct T(u8); struct U; struct V { f: u8 }";
    assert_eq!(names("a.rs", text), ["T", "U", "V", "f"]);
}

#[test]
fn s15_other_files_declare_nothing() {
    for path in ["a.py", "a.yml", "a.mjs", "Cargo.lock", "README", "a.md.txt"] {
        assert_eq!(
            names(path, "# Heading\nfn x() {}\nk = 1\n{\"k\": 1}\n"),
            Vec::<String>::new()
        );
    }
}
