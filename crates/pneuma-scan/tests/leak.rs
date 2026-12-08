//! The leak scan (`docs/contracts/scan.md`, sections 2 to 4): a generated
//! fixture for every term of the design's lexicon, every ordinary word in
//! prose and as a declared name, and the rules that decide a hit.

mod common;

use common::{config, design, terms, what};
use pneuma_scan::{leak, Config, DESIGN};

/// A term no fixture can hit by accident: the lexicon's longest term that
/// is not ordinary and has no alias after it.
fn plain_term() -> String {
    let mut plain: Vec<String> = terms()
        .into_iter()
        .filter(|(t, ordinary)| {
            !ordinary && !config().lexicon.term(t).is_some_and(|t| t.begins_alias())
        })
        .map(|(t, _)| t)
        .collect();
    plain.sort_by_key(|t| std::cmp::Reverse(t.len()));
    plain.into_iter().next().expect("a plain term")
}

/// A one-word term that is not ordinary and starts with a capital and a
/// lowercase letter.
fn capitalised_word() -> String {
    terms()
        .into_iter()
        .find(|(t, ordinary)| {
            let mut c = t.chars();
            !ordinary
                && c.next().is_some_and(char::is_uppercase)
                && c.next().is_some_and(char::is_lowercase)
                && t.chars().all(char::is_alphabetic)
                && !config().lexicon.term(t).is_some_and(|t| t.begins_alias())
        })
        .map(|(t, _)| t)
        .expect("a capitalised one-word term")
}

/// A one-word lowercase term that is not ordinary.
fn lowercase_word() -> String {
    terms()
        .into_iter()
        .find(|(t, ordinary)| !ordinary && t.chars().all(|c| c.is_ascii_lowercase()))
        .map(|(t, _)| t)
        .expect("a lowercase one-word term")
}

/// A term of capitals and digits that is not ordinary, such as a range's
/// member, and that a digit after it does not make another term.
fn code_term() -> String {
    terms()
        .into_iter()
        .find(|(t, ordinary)| {
            !ordinary
                && config().lexicon.term(&format!("{t}0")).is_none()
                && t.starts_with(|c: char| c.is_ascii_uppercase())
                && t.ends_with(|c: char| c.is_ascii_digit())
                && t.chars().all(|c| c.is_ascii_alphanumeric())
        })
        .map(|(t, _)| t)
        .expect("a code term")
}

fn scan(path: &str, text: &str) -> Vec<String> {
    what(&leak(config(), path, text.as_bytes()).findings)
}

#[test]
fn s6_every_term_not_ordinary_fails_in_prose() {
    let mut checked = 0;
    for (term, ordinary) in terms() {
        if ordinary {
            continue;
        }
        let text = format!("Some prose with {term} in it.\n");
        assert_eq!(
            scan("notes.md", &text),
            [term.as_str()],
            "{term:?} in prose"
        );
        let comment = format!("// A comment on {term}.\nfn f() {{}}\n");
        assert_eq!(
            scan("lib.rs", &comment),
            [term.as_str()],
            "{term:?} in a comment"
        );
        checked += 1;
    }
    assert_eq!(checked, terms().len() - config().ordinary.words().count());
    assert!(checked > 100);
}

#[test]
fn s6_every_term_fails_as_a_file_name() {
    for (term, _) in terms() {
        let path = format!("docs/{}.md", term.replace(' ', "-"));
        let found = leak(config(), &path, b"Plain text.\n").findings;
        assert_eq!(found.len(), 1, "{path:?}");
        assert_eq!((found[0].line, found[0].what.as_str()), (0, term.as_str()));
    }
}

#[test]
fn s7_a_term_stands_on_letter_and_digit_boundaries() {
    let w = capitalised_word();
    let l = lowercase_word();
    let c = code_term();
    // Inside a longer word, or beside a digit: no hit.
    for text in [
        format!("{w}s and X{w} and {w}2 and 2{w}"),
        format!("{l}s, un{l}, {l}9"),
        format!("{c}0, 9{c}, 0x{c}, {c}x"),
    ] {
        assert_eq!(scan("a.md", &text), Vec::<String>::new(), "{text:?}");
    }
    // Beside punctuation, an underscore or a hyphen, or at a capital: a hit.
    for (text, term) in [
        (format!("({w})"), &w),
        (format!("x_{w}_y"), &w),
        (format!("x-{w}-y"), &w),
        (format!("new{w}Thing"), &w),
        (format!("{l}Thing"), &l),
        (format!("[{c}]"), &c),
        (format!("x_{c}"), &c),
        (w.clone(), &w),
    ] {
        assert_eq!(scan("a.md", &text), [term.as_str()], "{text:?}");
    }
    // Case counts.
    assert_eq!(scan("a.md", &w.to_uppercase()), Vec::<String>::new());
    assert_eq!(scan("a.md", &l.to_uppercase()), Vec::<String>::new());
}

#[test]
fn s8_a_phrase_matches_across_separators() {
    let lex = &config().lexicon;
    let phrase = terms()
        .into_iter()
        .find(|(t, o)| {
            !o && t.split(' ').count() == 3
                && t.chars().all(|c| c.is_ascii_alphabetic() || c == ' ')
                && t.split(' ').all(|w| lex.term(w).is_none())
        })
        .map(|(t, _)| t)
        .expect("a three-word term none of whose words is a term");
    for sep in ["_", "-", "\n", "  ", " \t", "_-"] {
        let text = format!("x {} y\n", phrase.replace(' ', sep));
        let found = leak(config(), "a.md", text.as_bytes()).findings;
        assert_eq!(what(&found), [phrase.as_str()], "{sep:?}");
        assert_eq!(found[0].line, 1);
    }
    let joined = phrase.replace(' ', "");
    assert_eq!(scan("a.md", &joined), Vec::<String>::new());
    let dotted = phrase.replace(' ', ".");
    assert_eq!(scan("a.md", &dotted), Vec::<String>::new());
}

#[test]
fn s9_the_longest_term_wins() {
    let lex = &config().lexicon;
    let mut pairs = 0;
    for long in lex.terms() {
        for short in lex.terms() {
            let (l, s) = (long.text(), short.text());
            if l.len() > s.len() && l.starts_with(s) && l.as_bytes()[s.len()] == b' ' {
                assert_eq!(
                    scan("a.md", &format!("so {l} here")),
                    [l.to_owned()],
                    "{l:?} over {s:?}"
                );
                pairs += 1;
            }
        }
    }
    assert!(pairs >= 3, "{pairs}");
}

#[test]
fn s10_a_term_followed_by_its_alias_passes() {
    let mut seen = 0;
    for term in config().lexicon.terms() {
        for rest in term.alias_rests() {
            seen += 1;
            let t = term.text();
            let words = rest.join(" ");
            let capitalised: String = rest
                .iter()
                .map(|w| {
                    let mut c = w.chars();
                    c.next()
                        .map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
                })
                .collect();
            for text in [
                format!("The {t} {words} is here."),
                format!("The {t}_{} is here.", rest.join("_")),
                format!("Two {t} {words}s here."),
                format!("The {t}\n{words}."),
                format!("The {t} {}.", words.to_uppercase()),
            ] {
                assert_eq!(scan("a.md", &text), Vec::<String>::new(), "{text:?}");
            }
            // As a name: snake case and camel case.
            for text in [
                format!("fn check_{t}_{}() {{}}\n", rest.join("_")),
                format!("struct {t}{capitalised};\n"),
            ] {
                assert_eq!(scan("a.rs", &text), Vec::<String>::new(), "{text:?}");
            }
            // Without the alias: refused as a name, ordinary or not.
            assert_eq!(
                scan("a.rs", &format!("fn check_{t}() {{}}\n")),
                [t.to_owned()]
            );
            assert_eq!(
                scan("a.rs", &format!("fn check_{t}_other() {{}}\n")),
                [t.to_owned()]
            );
            assert_eq!(
                scan("a.rs", &format!("fn {t}{words}() {{}}\n")),
                Vec::<String>::new()
            );
        }
    }
    assert_eq!(seen, 2);
}

#[test]
fn s10_an_alias_of_several_words_must_follow_in_full() {
    let names = format!(
        "sha256 = [\"{}\"]\n",
        pneuma_scan::digest("zorblax")
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    let rows = [("Zorb", "Zorb glim stone"), ("Quib", "Quib glim2 stone")];
    let c = Config::parse(&design(&rows), "", "", &names).expect("a configuration");
    let found = |text: &str| what(&leak(&c, "a.md", text.as_bytes()).findings);
    for text in [
        "A Zorb glim stone.",
        "A Zorb-glim_stone.",
        "A ZorbGlimStone.",
        "A QuibGlim2 stone.",
    ] {
        assert_eq!(found(text), Vec::<String>::new(), "{text:?}");
    }
    // Each word but the last ends on a boundary, and a digit before a
    // capital is none.
    assert_eq!(found("A QuibGlim2Stone."), ["Quib"]);
    for text in [
        "A Zorb glim.",
        "A Zorb glimmer stone.",
        "A Zorb stone glim.",
        "A Zorb glim, stone.",
    ] {
        assert_eq!(found(text), ["Zorb"], "{text:?}");
    }
}

#[test]
fn s11_code_spans_that_name_a_file_or_an_id_are_exempt() {
    let t = plain_term();
    for span in [
        format!("`docs/{t}.md`"),
        format!("`{t}.py`"),
        format!("`{t}::new`"),
        format!("`{t}:12`"),
        format!("`a/{t}`"),
        format!("``x {t} ` y.z``"),
        format!("`{t} 2.rs`"),
    ] {
        assert_eq!(
            scan("a.md", &format!("See {span} here.\n")),
            Vec::<String>::new(),
            "{span}"
        );
    }
    assert_eq!(
        scan("a.rs", &format!("/// See `crates/{t}.rs`.\nfn f() {{}}\n")),
        Vec::<String>::new()
    );
}

#[test]
fn s11_a_bare_term_in_a_code_span_fails() {
    let t = plain_term();
    for span in [
        format!("`{t}`"),
        format!("``x {t} ` y``"),
        format!("`{t}.`"),
        format!("`.{t}`"),
        format!("`{t} at 3.5`"),
        format!("`{t}._`"),
        format!("`{t}:x`"),
        format!("`{t}: 1`"),
        // A dot after a space or a bracket starts no extension.
        format!("`{t} .md`"),
        format!("`({t}).x`"),
    ] {
        assert_eq!(
            scan("a.md", &format!("See {span} here.\n")),
            [t.as_str()],
            "{span}"
        );
    }
    assert_eq!(
        scan("a.rs", &format!("/// See `{t}`.\nfn f() {{}}\n")),
        [t.as_str()]
    );
    // A bare span and a span that names a file, on one line, either way
    // round: only the bare one is read.
    assert_eq!(scan("a.md", &format!("`{t}` and `a/{t}`\n")), [t.as_str()]);
    assert_eq!(scan("a.md", &format!("`a/{t}` and `{t}`\n")), [t.as_str()]);
    assert_eq!(
        scan("a.md", &format!("`a/{t}` `{t}` `b/{t}`\n")),
        [t.as_str()]
    );
}

#[test]
fn s11_unclosed_runs_and_fences_are_scanned() {
    let t = plain_term();
    // An unclosed run of backticks is text; a run closes only on a run of
    // the same length, on the same line.
    assert_eq!(scan("a.md", &format!("A ` then {t}.\n")), [t.as_str()]);
    assert_eq!(scan("a.md", &format!("A `` then {t} `.\n")), [t.as_str()]);
    assert_eq!(scan("a.md", &format!("A `x/\n{t} y`.\n")), [t.as_str()]);
    assert_eq!(scan("a.md", &format!("`x/a` {t} `y/b`\n")), [t.as_str()]);
    assert_eq!(scan("a.md", &format!("``` {t} ``\n")), [t.as_str()]);
    // A run of two backticks is one run of length two: text between two
    // such spans is text, whatever names a file beside it.
    assert_eq!(
        scan("a.md", &format!("``x`` {t} a/b ``y``\n")),
        [t.as_str()]
    );
    // A blanked span keeps its bytes, so a later line is still its own.
    let wide = format!("See `\u{e9}/\u{e9}\u{e9}`.\n{t} here.\n");
    let found = leak(config(), "a.md", wide.as_bytes()).findings;
    assert_eq!((what(&found), found[0].line), (vec![t.clone()], 2));
    // A fenced block is scanned like any other text.
    let fenced = format!("Before.\n\n```text\n{t}\n```\n");
    let found = leak(config(), "a.md", fenced.as_bytes()).findings;
    assert_eq!(what(&found), [t.as_str()]);
    assert_eq!(found[0].line, 4);
}

#[test]
fn s12_section_two_of_the_design_is_exempt() {
    let t = plain_term();
    let text = design(&[(&t, "An alias")]) + &format!("\nAnd {t} after it.\n");
    let in_design = leak(config(), DESIGN, text.as_bytes()).findings;
    assert_eq!(
        what(&in_design),
        [t.as_str()],
        "only the line after section 2"
    );
    let lines = text.lines().count();
    assert_eq!(in_design[0].line as usize, lines);
    let before = format!("# Design\n\nFirst {t}.\n\n") + &design(&[(&t, "An alias")]);
    assert_eq!(
        what(&leak(config(), DESIGN, before.as_bytes()).findings),
        [t.as_str()]
    );
    // The same text at another path is not the design.
    let elsewhere = leak(config(), "docs/other.md", text.as_bytes()).findings;
    assert_eq!(elsewhere.len(), 2);
}

#[test]
fn s13_every_ordinary_word_passes_in_prose() {
    let words: Vec<String> = config().ordinary.words().map(str::to_owned).collect();
    assert!(!words.is_empty());
    for w in words {
        for (path, text) in [
            ("notes.md", format!("Some {w} in a paragraph.\n\n- and {w} in a list\n")),
            ("notes.md", format!("| a | {w} |\n|---|---|\n| {w} | b |\n")),
            ("lib.rs", format!("// A comment: {w}.\n/// A doc comment: {w}.\nfn f() {{ let x_{w} = \"a {w} b\"; g(x_{w}); }}\n")),
            ("lib.rs", format!("fn f(x_{w}: u8) -> u8 {{ S {{ x_{w}: 1 }}; x_{w} }}\n")),
            ("a.toml", format!("key = \"a {w} b\" # and {w}\nlist = [\"{w}\", 'x_{w}']\n")),
            ("a.json", format!("{{\"key\": \"a {w} b\", \"list\": [\"{w}\"]}}\n")),
            ("a.py", format!("def x_{w}():\n    return \"{w}\"\n")),
            ("a.yml", format!("x_{w}: {w}\n")),
        ] {
            assert_eq!(scan(path, &text), Vec::<String>::new(), "{w:?} in {path}: {text:?}");
        }
    }
}

#[test]
fn s14_every_ordinary_word_fails_as_a_declared_name() {
    let words: Vec<String> = config().ordinary.words().map(str::to_owned).collect();
    for w in words {
        for (path, text) in [
            ("notes.md", format!("# The {w} part\n")),
            ("notes.md", format!("Intro.\n\n### {w}\n")),
            ("lib.rs", format!("pub fn x_{w}() {{}}\n")),
            ("lib.rs", format!("struct X_{w};\n")),
            (
                "lib.rs",
                format!("pub struct S<T> {{\n    pub x_{w}: Vec<T>,\n}}\n"),
            ),
            ("lib.rs", format!("enum E {{\n    A,\n    X_{w}(u8),\n}}\n")),
            ("lib.rs", format!("enum E {{\n    A {{ x_{w}: u8 }},\n}}\n")),
            ("lib.rs", format!("const X_{w}: u8 = 1;\n")),
            ("lib.rs", format!("static mut X_{w}: u8 = 1;\n")),
            ("lib.rs", format!("trait X_{w} {{}}\n")),
            ("lib.rs", format!("type X_{w} = u8;\n")),
            ("lib.rs", format!("mod x_{w} {{}}\n")),
            ("lib.rs", format!("union U {{ x_{w}: u8 }}\n")),
            ("lib.rs", format!("macro_rules! x_{w} {{ () => {{}} }}\n")),
            ("a.toml", format!("x_{w} = 1\n")),
            ("a.toml", format!("[x_{w}]\nkey = 1\n")),
            ("a.toml", format!("[[a.x_{w}]]\n")),
            ("a.toml", format!("a.x_{w}.b = 1\n")),
            ("a.toml", format!("a = {{ b = 1, x_{w} = 2 }}\n")),
            ("a.toml", format!("\"x_{w}\" = 1\n")),
            ("a.json", format!("{{\"a\": {{\"x_{w}\": 1}}}}\n")),
            (&*format!("src/x_{w}.rs"), String::from("fn f() {}\n")),
            (&*format!("x_{w}/a.md"), String::from("Text.\n")),
        ] {
            assert_eq!(scan(path, &text), [w.as_str()], "{w:?} in {path}: {text:?}");
        }
    }
}

#[test]
fn s14_an_ordinary_word_in_a_heading_passes_only_in_a_span_that_names_a_file() {
    for w in config().ordinary.words() {
        assert_eq!(
            scan("a.md", &format!("## The `docs/{w}.md` file\n")),
            Vec::<String>::new()
        );
        assert_eq!(scan("a.md", &format!("## The `{w}` field\n")), [w]);
    }
}

#[test]
fn s16_an_allow_entry_passes_its_lines_only() {
    let t = plain_term();
    let allow =
        "[[allow]]\npath = \"docs/a.md\"\nline = \"A known line\"\nreason = \"A fixture.\"\n";
    let c = Config::parse(
        &common::read(DESIGN),
        &common::read(pneuma_scan::ORDINARY),
        allow,
        &common::read(pneuma_scan::NAMES),
    )
    .expect("a configuration");
    let text = format!("A known line, with {t}.\nAnother line, with {t}.\n");
    let s = leak(&c, "docs/a.md", text.as_bytes());
    assert_eq!(what(&s.findings), [t.as_str()]);
    assert_eq!(s.findings[0].line, 2);
    assert_eq!(s.used.into_iter().collect::<Vec<_>>(), [0]);
    // A pattern that reaches back into the line before never matches.
    let reach =
        "[[allow]]\npath = \"docs/a.md\"\nline = \"\\nAnother line\"\nreason = \"A fixture.\"\n";
    let r = Config::parse(
        &common::read(DESIGN),
        &common::read(pneuma_scan::ORDINARY),
        reach,
        &common::read(pneuma_scan::NAMES),
    )
    .expect("a configuration");
    let s = leak(&r, "docs/a.md", text.as_bytes());
    assert_eq!((s.findings.len(), s.used.len()), (2, 0));
    let other = leak(&c, "docs/b.md", text.as_bytes());
    assert_eq!(other.findings.len(), 2);
    assert!(other.used.is_empty());
    // A file name is never allowed.
    let named = leak(
        &c,
        &format!("docs/{}.md", t.replace(' ', "-")),
        b"A known line\n",
    );
    assert_eq!(what(&named.findings), [t]);
}

#[test]
fn s27_a_file_that_is_not_utf8_fails() {
    let found = leak(config(), "a.md", b"text \xff\xfe more").findings;
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].line, found[0].what.as_str()), (0, "not UTF-8"));
    let names = pneuma_scan::names_in(config(), "a.md", b"\xc3");
    assert_eq!(what(&names), ["not UTF-8"]);
}

#[test]
fn s29_findings_never_hold_the_line() {
    let t = plain_term();
    let marker = "zqxvmarker";
    let text = format!("Line one.\n{marker} {t} {marker}\n");
    let found = leak(config(), "docs/a.md", text.as_bytes()).findings;
    assert_eq!(found.len(), 1);
    let shown = found[0].to_string();
    assert_eq!(shown, format!("docs/a.md:2: {t}"));
    assert!(!shown.contains(marker));
}
