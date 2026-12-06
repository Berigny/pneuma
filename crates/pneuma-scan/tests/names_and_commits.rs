//! The model-name scan and the commit scan (`docs/contracts/scan.md`,
//! sections 5 and 6). Model names here are synthetic words whose digests
//! each test lists itself; the repository's own list is only loaded.

mod common;

use common::{config, read, terms, what};
use pneuma_scan::{commits, digest, names_in, Config, Names, ALLOW, ATTRIBUTION, DESIGN, ORDINARY};

/// A configuration whose names list holds the digests of `listed`.
fn with_names(listed: &[&str]) -> Config {
    let hex = |w: &str| {
        digest(w)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let entries: Vec<String> = listed.iter().map(|w| format!("\"{}\"", hex(w))).collect();
    let names = format!("sha256 = [{}]\n", entries.join(", "));
    Config::parse(&read(DESIGN), &read(ORDINARY), &read(ALLOW), &names).expect("a configuration")
}

fn label(word: &str) -> String {
    let d = digest(word);
    let hex: String = d[..6].iter().map(|b| format!("{b:02x}")).collect();
    format!("model name {hex}")
}

#[test]
fn s21_a_hashed_word_fails_in_any_case() {
    let c = with_names(&["zorblax"]);
    for text in [
        "the zorblax",
        "The Zorblax.",
        "ZORBLAX-7",
        "x_zorblax_y",
        "(zorblax)",
    ] {
        let found = names_in(&c, "a.md", text.as_bytes());
        assert_eq!(what(&found), [label("zorblax")], "{text:?}");
    }
    for text in [
        "zorblaxes",
        "unzorblax",
        "ZORBLAXES",
        "UNZORBLAX",
        "zorbla x",
        "MyZorblax",
        "my2zorblax",
    ] {
        assert!(names_in(&c, "a.md", text.as_bytes()).is_empty(), "{text:?}");
    }
    let found = names_in(&c, "a.md", b"one\ntwo\nthree zorblax\n");
    assert_eq!(found[0].line, 3);
    assert_eq!(
        found[0].to_string(),
        format!("a.md:3: {}", label("zorblax"))
    );
}

#[test]
fn s21_a_hashed_word_fails_with_digits_or_a_hump_after_it() {
    let c = with_names(&["zorblax"]);
    for text in [
        "zorblax2",
        "Zorblax3.5",
        "ZORBLAX7B",
        "Zorblax4o",
        "zorblaxV3",
        "ZorblaxCoder",
        "ZORBLAXCoder",
    ] {
        let found = names_in(&c, "a.md", text.as_bytes());
        assert_eq!(what(&found), [label("zorblax")], "{text:?}");
    }
    // A listed name that is a word's start up to a boundary, not only its
    // first piece.
    let c = with_names(&["zorblaxv"]);
    assert_eq!(
        what(&names_in(&c, "a.md", b"ZorblaxV3")),
        [label("zorblaxv")]
    );
    assert!(names_in(&c, "a.md", b"Zorblax V3").is_empty());
    // One finding per digest in a word.
    let c = with_names(&["zorblax", "zorblax2"]);
    assert_eq!(
        what(&names_in(&c, "a.md", b"Zorblax2b")).len(),
        2,
        "the start and the longer start"
    );
}

#[test]
fn s21_a_hashed_pair_fails_when_adjacent() {
    let c = with_names(&["quib zan"]);
    for text in [
        "a quib zan",
        "Quib  Zan",
        "quib-zan",
        "quib_zan",
        "QUIB\tZAN",
        "quib -_ zan",
    ] {
        assert_eq!(
            what(&names_in(&c, "a.md", text.as_bytes())),
            [label("quib zan")],
            "{text:?}"
        );
    }
    for text in [
        "quib. zan",
        "quib, zan",
        "quib/zan",
        "quib x zan",
        "quibzan",
        "QuibZan",
    ] {
        assert!(names_in(&c, "a.md", text.as_bytes()).is_empty(), "{text:?}");
    }
    // Each word alone is not listed.
    assert!(names_in(&c, "a.md", b"quib and zan").is_empty());
}

#[test]
fn s21_a_hashed_pair_fails_across_one_line_break() {
    let c = with_names(&["quib zan"]);
    for text in [
        "A wrapped line ends with quib\nzan begins the next.",
        "quib  \r\n  zan",
        "// a comment that ends quib\n//   zan goes on",
        "/// quib\n/// zan",
        "//! quib\n//! zan",
        "# quib\n# zan",
        "> quib\n> zan",
        " * quib\n * zan",
        "quib-\nzan",
    ] {
        let found = names_in(&c, "a.md", format!("first\n{text}").as_bytes());
        assert_eq!(what(&found), [label("quib zan")], "{text:?}");
        assert_eq!(found[0].line, 2, "{text:?}");
    }
    for text in [
        "quib\n\nzan",
        "quib\n \nzan",
        "quib.\nzan",
        "quib\n.zan",
        "quib\n// .zan",
        "> quib\n>\n> zan",
    ] {
        assert!(names_in(&c, "a.md", text.as_bytes()).is_empty(), "{text:?}");
    }
    let found = commits(
        &c,
        "area: a subject\n\nA body that wraps its line at quib\nzan, as bodies do.\n",
    );
    assert_eq!(what(&found), [label("quib zan")]);
    assert_eq!(found[0].line, 3);
}

#[test]
fn s21_a_pair_after_a_word_with_no_neighbour_is_still_read() {
    let c = with_names(&["quib zan"]);
    let found = names_in(&c, "a.md", b"end.\nquib zan quib\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 2);
}

#[test]
fn s23_a_path_is_scanned_for_names() {
    let c = with_names(&["zorblax"]);
    let found = names_in(&c, "docs/zorblax-notes.md", b"Plain text.\n");
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].line, found[0].path.as_str()),
        (0, "docs/zorblax-notes.md")
    );
}

#[test]
fn s23_the_repositorys_names_load() {
    let c = config();
    assert!(c.names.len() >= 10);
    let synthetic = Names::from_digests([digest("zorblax")]).expect("a names list");
    assert_eq!(synthetic.len(), 1);
}

/// A term of the lexicon that is not ordinary and no alias may follow.
fn term() -> String {
    terms()
        .into_iter()
        .find(|(t, o)| !o && !config().lexicon.term(t).is_some_and(|t| t.begins_alias()))
        .map(|(t, _)| t)
        .expect("a term")
}

#[test]
fn s24_every_term_fails_in_a_commit_message() {
    for (t, ordinary) in terms() {
        let message = format!("area: a subject\n\nA body that names {t} once.\n");
        let found = commits(config(), &message);
        if ordinary {
            assert!(found.is_empty(), "{t:?}");
        } else {
            assert_eq!(what(&found), [t.as_str()], "{t:?}");
            assert_eq!((found[0].path.as_str(), found[0].line), ("commit 1", 3));
        }
        let subject = format!("area: {t}\n");
        assert_eq!(commits(config(), &subject).is_empty(), ordinary, "{t:?}");
    }
}

#[test]
fn s24_code_spans_in_a_message_that_name_a_file_are_exempt() {
    let t = term();
    let message = format!("area: a subject\n\nThe file `docs/{t}.md` is named.\n");
    assert!(commits(config(), &message).is_empty());
    let bare = format!("area: a subject\n\nThe word `{t}` is named.\n");
    assert_eq!(what(&commits(config(), &bare)), [t.as_str()]);
}

/// The attribution trailer's lines, as this repository's commits end.
fn attribution(name: &str) -> String {
    format!(
        "{}: {name} <x@example.invalid>\n{}: https://example.invalid/session\n",
        ATTRIBUTION[0], ATTRIBUTION[1]
    )
}

#[test]
fn s25_the_attribution_trailer_is_ignored() {
    let c = with_names(&["zorblax"]);
    let t = term();
    let message = format!("area: a subject\n\nA body.\n\n{}", attribution("Zorblax"));
    assert!(commits(&c, &message).is_empty());
    // Tokens compare without case, as Git compares them.
    let lower = format!(
        "area: s\n\nA body.\n\n{}: Zorblax\n",
        ATTRIBUTION[0].to_lowercase()
    );
    assert!(commits(&c, &lower).is_empty());
    // The same lines in the body are read.
    let body = format!(
        "area: a subject\n\n{}\nA last line {t}.\n",
        attribution("Zorblax")
    );
    let found = commits(&c, &body);
    assert_eq!(what(&found), [label("zorblax"), t.clone()]);
    assert_eq!((found[0].line, found[1].line), (3, 6));
}

#[test]
fn s25_other_trailer_lines_are_read() {
    let c = with_names(&["zorblax"]);
    let t = term();
    // Beside the attribution, a trailer line of any other token is read.
    for token in ["Refs", "See", "Fixes", "Generated-By", "X", "Note-Id"] {
        let message = format!(
            "area: a subject\n\nA body.\n\n{token}: the {t} rewrite\n{}",
            attribution("Zorblax")
        );
        let found = commits(&c, &message);
        assert_eq!(what(&found), [t.as_str()], "{token}");
        assert_eq!(found[0].line, 5, "{token}");
        let named = format!("area: s\n\nA body.\n\n{token}: Zorblax\n");
        assert_eq!(what(&commits(&c, &named)), [label("zorblax")], "{token}");
    }
    // A token that only begins with the attribution's is another token.
    let longer = format!("area: s\n\nA body.\n\n{}-Note: Zorblax\n", ATTRIBUTION[0]);
    assert_eq!(what(&commits(&c, &longer)), [label("zorblax")]);
}

#[test]
fn s25_only_a_trailer_paragraph_holds_the_attribution() {
    let c = with_names(&["zorblax"]);
    let t = term();
    // A message of one paragraph has no trailer, even in trailer form.
    let one = attribution("Zorblax");
    assert_eq!(what(&commits(&c, &one)), [label("zorblax")]);
    // A blank line of spaces before it is no paragraph.
    let spaced = format!(" \n{}", attribution("Zorblax"));
    assert_eq!(what(&commits(&c, &spaced)), [label("zorblax")]);
    // A last paragraph with any line that is not a trailer is read whole.
    let mixed = format!("area: s\n\n{}not a trailer\n", attribution("Zorblax"));
    assert_eq!(what(&commits(&c, &mixed)), [label("zorblax")]);
    for line in [
        format!("Note Id: {t}"),
        format!("-Note: {t}"),
        format!("Note-Id:{t}"),
    ] {
        let message = format!("area: s\n\n{line}\n{}", attribution("Zorblax"));
        assert_eq!(
            what(&commits(&c, &message)),
            [t.clone(), label("zorblax")],
            "{line:?}"
        );
    }
    let empty_value = format!(
        "area: s\n\nA body {t}.\n\nNote-Id: \n{}",
        attribution("Zorblax")
    );
    assert_eq!(
        what(&commits(&c, &empty_value)),
        [t.clone(), label("zorblax")]
    );
}

#[test]
fn s26_records_name_their_commit() {
    let t = term();
    let a = "a".repeat(40);
    let b = "0123456789abcdef".repeat(4);
    let input = format!(
        "{a}\narea: one\n\nBody with {t}.\n\0\n{b}\narea: two {t}\n\0\nno id here\n\nand {t}\n\0\n\n\0"
    );
    let found = commits(config(), &input);
    let got: Vec<(String, u32)> = found.iter().map(|f| (f.path.clone(), f.line)).collect();
    assert_eq!(
        got,
        [
            (format!("commit {a}"), 3),
            (format!("commit {b}"), 1),
            ("commit 3".to_owned(), 3),
        ]
    );
    // Not a full id: read as the message's first line.
    let short = format!("{}\nbody {t}\n", "a".repeat(39));
    assert_eq!(commits(config(), &short)[0].line, 2);
    let upper = format!("{}\nbody {t}\n", "A".repeat(40));
    assert_eq!(commits(config(), &upper)[0].path, "commit 1");
}
