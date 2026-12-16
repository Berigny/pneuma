//! The lists under `scan/` (`docs/contracts/scan.md`, section 4): every
//! entry needs its fields and a reason, ordinary words must be terms, and
//! digests must be digests.

mod common;

use common::{config, read};
use pneuma_scan::{
    allow, digest, kept, names, ordinary, Config, ScanError, ALLOW, DESIGN, KEPT, NAMES, ORDINARY,
};

/// A real term, for an ordinary entry.
fn a_term() -> String {
    config().lexicon.terms()[0].text().to_owned()
}

#[test]
fn s18_an_allow_entry_needs_a_reason() {
    for reason in ["", "reason = \"\"\n", "reason = \"  \"\n"] {
        let text = format!("# A list\n\n[[allow]]\npath = \"a.md\"\nline = \"x\"\n{reason}");
        assert_eq!(
            allow(&text),
            Err(ScanError::MissingReason {
                file: ALLOW,
                line: 3
            }),
            "{reason:?}"
        );
    }
    let e = ScanError::MissingReason {
        file: ALLOW,
        line: 3,
    };
    assert_eq!(e.code(), "missing-reason");
    assert_eq!(
        e.to_string(),
        "missing-reason: scan/allow.toml line 3 gives no reason"
    );
}

#[test]
fn s18_an_allow_entry_needs_a_path_and_a_line() {
    let no_path = "[[allow]]\nline = \"x\"\nreason = \"r\"\n";
    let no_line = "[[allow]]\npath = \"a.md\"\nline = \" \"\nreason = \"r\"\n";
    assert_eq!(
        allow(no_path),
        Err(ScanError::MissingField {
            file: ALLOW,
            line: 1,
            field: "path"
        })
    );
    assert_eq!(
        allow(no_line),
        Err(ScanError::MissingField {
            file: ALLOW,
            line: 1,
            field: "line"
        })
    );
    let unknown = "[[allow]]\npath = \"a.md\"\nline = \"x\"\nreason = \"r\"\nterm = \"t\"\n";
    assert!(matches!(
        allow(unknown),
        Err(ScanError::NotReadable { file: ALLOW, .. })
    ));
    assert!(matches!(
        allow("[[allow]\n"),
        Err(ScanError::NotReadable {
            file: ALLOW,
            line: 1
        })
    ));
}

#[test]
fn s18_allow_entries_load_in_order() {
    let text = "[[allow]]\npath = \"a.md\"\nline = \"x\"\nreason = \"one\"\n\n[[allow]]\npath = \"b.md\"\nline = \"y\"\nreason = \"two\"\n";
    let a = allow(text).expect("an allow list");
    let got: Vec<(&str, &str, &str, u32)> = a
        .entries()
        .iter()
        .map(|e| (e.path.as_str(), e.line.as_str(), e.reason.as_str(), e.at))
        .collect();
    assert_eq!(got, [("a.md", "x", "one", 1), ("b.md", "y", "two", 6)]);
    assert_eq!(a.find("b.md", "a y here"), Some(1));
    assert_eq!(a.find("b.md", "a x here"), None);
    assert_eq!(a.find("a.md", "a x and y"), Some(0));
    assert_eq!(allow("").expect("an empty list").entries().len(), 0);
}

#[test]
fn s19_an_ordinary_entry_needs_a_reason() {
    let t = a_term();
    for reason in ["", "reason = \"\"\n", "reason = \"\\t\"\n"] {
        let text = format!("[[word]]\nterm = \"{t}\"\n{reason}");
        assert_eq!(
            ordinary(&text, &config().lexicon),
            Err(ScanError::MissingReason {
                file: ORDINARY,
                line: 1
            }),
            "{reason:?}"
        );
    }
}

#[test]
fn s19_an_ordinary_entry_must_be_a_term_listed_once() {
    let lex = &config().lexicon;
    let t = a_term();
    let not_a_term = "[[word]]\nterm = \"zqxv\"\nreason = \"r\"\n";
    assert_eq!(
        ordinary(not_a_term, lex),
        Err(ScanError::NotATerm { line: 1 })
    );
    let twice = format!(
        "[[word]]\nterm = \"{t}\"\nreason = \"r\"\n[[word]]\nterm = \"{t}\"\nreason = \"r\"\n"
    );
    assert_eq!(
        ordinary(&twice, lex),
        Err(ScanError::ListedTwice {
            file: ORDINARY,
            line: 4
        })
    );
    let no_term = "[[word]]\nreason = \"r\"\n";
    assert_eq!(
        ordinary(no_term, lex),
        Err(ScanError::MissingField {
            file: ORDINARY,
            line: 1,
            field: "term"
        })
    );
    let once = format!("[[word]]\nterm = \"{t}\"\nreason = \"r\"\n");
    let o = ordinary(&once, lex).expect("an ordinary list");
    assert!(o.contains(&t));
    assert_eq!(o.words().collect::<Vec<_>>(), [t.as_str()]);
}

#[test]
fn s19_a_config_refuses_each_bad_list() {
    let (d, o, a, n) = (read(DESIGN), read(ORDINARY), read(ALLOW), read(NAMES));
    assert!(Config::parse(&d, &o, &a, &n).is_ok());
    assert_eq!(
        Config::parse("", &o, &a, &n).err(),
        Some(ScanError::EmptyLexicon)
    );
    let bad = "[[word]]\nterm = \"zqxv\"\nreason = \"r\"\n";
    assert_eq!(
        Config::parse(&d, bad, &a, &n).err(),
        Some(ScanError::NotATerm { line: 1 })
    );
    let bad = "[[allow]]\npath = \"a\"\nline = \"b\"\n";
    assert!(matches!(
        Config::parse(&d, &o, bad, &n),
        Err(ScanError::MissingReason { .. })
    ));
    assert_eq!(
        Config::parse(&d, &o, &a, "sha256 = []\n").err(),
        Some(ScanError::EmptyNames)
    );
}

#[test]
fn s20_the_repositorys_lists_load() {
    let c = config();
    assert!(c.ordinary.words().count() >= 10);
    for w in c.ordinary.words() {
        assert!(c.lexicon.term(w).is_some(), "{w:?}");
    }
    assert!(!c.allow.entries().is_empty());
    for e in c.allow.entries() {
        assert!(!e.reason.trim().is_empty());
    }
    assert!(c.names.len() >= 10);
    assert!(!c.names.is_empty());
}

#[test]
fn s22_names_must_be_digests() {
    let d = |w: &str| {
        digest(w)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let one = d("zorblax");
    let ok = format!("sha256 = [\"{one}\", \"{}\"]\n", d("quib zan"));
    let n = names(&ok).expect("a names list");
    assert_eq!(n.len(), 2);
    assert!(n.contains(&digest("zorblax")));
    assert!(!n.contains(&digest("zorblaxx")));
    let upper = format!("sha256 = [\n  \"{}\",\n]\n", one.to_uppercase());
    assert_eq!(
        names(&upper),
        Err(ScanError::NotADigest {
            file: NAMES,
            line: 2
        })
    );
    let short = format!("sha256 = [\"{}\"]\n", &one[..63]);
    assert_eq!(
        names(&short),
        Err(ScanError::NotADigest {
            file: NAMES,
            line: 1
        })
    );
    let long = format!("sha256 = [\"{one}0\"]\n");
    assert_eq!(
        names(&long),
        Err(ScanError::NotADigest {
            file: NAMES,
            line: 1
        })
    );
    let not_hex = format!("sha256 = [\"{}g\"]\n", &one[..63]);
    assert_eq!(
        names(&not_hex),
        Err(ScanError::NotADigest {
            file: NAMES,
            line: 1
        })
    );
    let twice = format!("sha256 = [\n\"{one}\",\n\"{one}\",\n]\n");
    assert_eq!(
        names(&twice),
        Err(ScanError::ListedTwice {
            file: NAMES,
            line: 3
        })
    );
    assert_eq!(names("sha256 = []\n"), Err(ScanError::EmptyNames));
    assert!(matches!(
        names(""),
        Err(ScanError::NotReadable { file: NAMES, .. })
    ));
    assert!(matches!(
        names("sha256 = [1]\n"),
        Err(ScanError::NotReadable { .. })
    ));
}

#[test]
fn s22_the_repositorys_names_are_sorted_digests() {
    let text = read(NAMES);
    let entries: Vec<&str> = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"'))
        .map(|l| l.trim_end_matches("\","))
        .collect();
    assert_eq!(entries.len(), config().names.len());
    let mut sorted = entries.clone();
    sorted.sort_unstable();
    assert_eq!(entries, sorted);
}

#[test]
fn error_codes_are_fixed() {
    let all = [
        (ScanError::EmptyLexicon, "empty-lexicon"),
        (ScanError::DesignTable { line: 1 }, "design-table"),
        (
            ScanError::NotReadable {
                file: NAMES,
                line: 1,
            },
            "not-readable",
        ),
        (
            ScanError::MissingField {
                file: ALLOW,
                line: 1,
                field: "path",
            },
            "missing-field",
        ),
        (
            ScanError::MissingReason {
                file: ALLOW,
                line: 1,
            },
            "missing-reason",
        ),
        (ScanError::NotATerm { line: 1 }, "not-a-term"),
        (
            ScanError::ListedTwice {
                file: NAMES,
                line: 1,
            },
            "listed-twice",
        ),
        (
            ScanError::NotADigest {
                file: NAMES,
                line: 1,
            },
            "not-a-digest",
        ),
        (ScanError::EmptyNames, "empty-names"),
        (ScanError::Read { path: "a".into() }, "read"),
        (ScanError::Git, "git"),
        (
            ScanError::Cargo {
                command: "metadata",
            },
            "cargo",
        ),
    ];
    for (e, code) in all {
        assert_eq!(e.code(), code);
        assert!(e.to_string().starts_with(&format!("{code}: ")), "{e}");
    }
}

#[test]
fn s60_kept_files_need_a_path_a_digest_and_a_reason() {
    let hex = "ab".repeat(32);
    let ok = format!(
        "# Two files.\n\n[[kept]]\npath = \"a/b.json\"\nsha256 = \"{hex}\"\nreason = \"A fixture.\"\n\n[[kept]]\npath = \"a/c.json\"\nsha256 = \"{hex}\"\nreason = \"A fixture.\"\n"
    );
    let k = kept(&ok).expect("a kept list");
    assert_eq!(k.entries().len(), 2);
    assert_eq!(k.entries()[0].at, 3);
    assert_eq!(k.entries()[0].sha256, [0xab; 32]);
    assert_eq!(k.find("a/c.json"), Some(1));
    assert_eq!(k.find("a/d.json"), None);
    assert!(kept("").expect("an empty list").entries().is_empty());
    let entry = |path: &str, sha: &str, reason: &str| {
        let mut e = String::from("[[kept]]\n");
        for (key, value) in [("path", path), ("sha256", sha), ("reason", reason)] {
            if !value.is_empty() {
                e.push_str(&format!("{key} = \"{value}\"\n"));
            }
        }
        kept(&e)
    };
    for (field, e) in [
        ("path", entry("", &hex, "Why.")),
        ("path", entry("  ", &hex, "Why.")),
        ("sha256", entry("a", "", "Why.")),
    ] {
        assert_eq!(
            e,
            Err(ScanError::MissingField {
                file: KEPT,
                line: 1,
                field
            })
        );
    }
    assert_eq!(
        entry("a", &hex, ""),
        Err(ScanError::MissingReason {
            file: KEPT,
            line: 1
        })
    );
    // Not 64 lowercase hex digits.
    for bad in [
        hex.to_uppercase(),
        hex[..63].to_owned(),
        format!("{hex}0"),
        format!("{}g", &hex[..63]),
    ] {
        assert_eq!(
            entry("a", &bad, "Why."),
            Err(ScanError::NotADigest {
                file: KEPT,
                line: 1
            }),
            "{bad}"
        );
    }
    let twice = format!(
        "[[kept]]\npath = \"a\"\nsha256 = \"{hex}\"\nreason = \"Why.\"\n[[kept]]\npath = \"a\"\nsha256 = \"{hex}\"\nreason = \"Why.\"\n"
    );
    assert_eq!(
        kept(&twice),
        Err(ScanError::ListedTwice {
            file: KEPT,
            line: 5
        })
    );
    assert!(matches!(
        kept("[[kept]]\npath = \"a\"\nother = 1\n"),
        Err(ScanError::NotReadable { file: KEPT, .. })
    ));
    // The repository's list loads.
    kept(&read(KEPT)).expect("the repository's kept list");
}
