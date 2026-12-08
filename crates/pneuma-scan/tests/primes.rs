//! The word-to-prime check (`docs/contracts/scan.md`, section 11): a JSON,
//! TOML or CSV file outside the lattice's own data that maps words to
//! lattice primes fails, at the line where the table starts.

// Reads the lattice's vectors.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

mod common;

use common::Fixture;
use pneuma_scan::{
    lattice_primes, primes, run_checks, slots, Check, Input, LATTICE_PRIMES, PRIMES_EXEMPT,
    ROW_CELLS, TABLE_WORDS,
};

fn found(path: &str, text: &str) -> Vec<String> {
    primes(path, text.as_bytes(), &lattice_primes())
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Asserts that each file is a table at the given lines.
fn tables(cases: &[(&str, &str, &[u32])]) {
    for (path, text, lines) in cases {
        let want: Vec<String> = lines
            .iter()
            .map(|l| format!("{path}:{l}: words mapped to lattice primes"))
            .collect();
        assert_eq!(found(path, text), want, "{text}");
    }
}

#[test]
fn s47_a_json_table_of_words_and_primes_fails() {
    tables(&[
        // Keyed by word.
        ("a.json", r#"{"north": 2, "south": 3, "east": 5}"#, &[1]),
        // Nested, keyed records, rows either way round, records with named
        // fields, and primes written as decimal strings.
        (
            "a.json",
            "{\n  \"about\": \"x\",\n  \"words\": {\n    \"north\": 2,\n    \"south\": 3,\n    \"east\": 5\n  }\n}\n",
            &[3],
        ),
        (
            "a.json",
            r#"{"north": {"prime": 2, "n": 1}, "south": {"prime": 3, "n": 1}, "east": {"prime": 5, "n": 1}}"#,
            &[1],
        ),
        ("a.json", r#"[["north", 2], ["south", 3], ["east", 5]]"#, &[1]),
        ("a.json", "[\n  [2, \"north\"],\n  [3, \"south\"],\n  [5, \"east\"]\n]", &[1]),
        (
            "a.json",
            "{\"rows\":\n[{\"word\": \"north\", \"prime\": 2}, {\"word\": \"south\", \"prime\": 3}, {\"prime\": 5, \"word\": \"east\"}]}",
            &[2],
        ),
        ("a.json", r#"{"north": "2", "south": "3", "east": "5"}"#, &[1]),
        // Words of two letters; an empty string is no integer.
        ("a.json", r#"{"ab": 2, "cd": 3, "ef": 5}"#, &[1]),
        (
            "a.json",
            r#"{"north": 2, "south": 3, "east": 5, "west": ""}"#,
            &[1],
        ),
        // Phrases, other letters, the lattice's last primes, and a
        // repeated word that counts once with others.
        (
            "a.json",
            r#"{"due date": 1733, "next step": 1723, "open item": 1721}"#,
            &[1],
        ),
        ("a.json", r#"[["été", 7], ["Größe", 11], ["день", 13]]"#, &[1]),
        (
            "a.json",
            r#"[["north", 2], ["north", 3], ["south", 5], ["east", 7]]"#,
            &[1],
        ),
        // Two tables, one inside the other's records.
        (
            "a.json",
            "[\n{\"name\": \"north\", \"code\": 2, \"parts\": {\"left\": 3, \"right\": 5, \"top\": 7}},\n{\"name\": \"south\", \"code\": 3, \"parts\": {}},\n{\"name\": \"east\", \"code\": 5, \"parts\": {}}\n]",
            &[1, 2],
        ),
        // Two tables past the first line: each is found at its own line.
        (
            "a.json",
            "{\n\"ab\": {\"north\": 2, \"south\": 3, \"east\": 5},\n\"cd\": 1,\n\"ef\": {\"north\": 7, \"south\": 11, \"east\": 13}\n}\n",
            &[2, 4],
        ),
    ]);
}

#[test]
fn s47_a_toml_or_csv_table_fails() {
    tables(&[
        ("a.toml", "north = 2\nsouth = 3\neast = 5\n", &[1]),
        (
            "a.toml",
            "title = \"x\"\n\n[words]\nnorth = 2\nsouth = 3\neast = 5\n",
            &[3],
        ),
        (
            "a.toml",
            "words = { north = 0x2, south = 0o3, east = 0b101 }\n",
            &[1],
        ),
        (
            "a.toml",
            "[[word]]\nname = \"north\"\nprime = 2\n\n[[word]]\nname = \"south\"\nprime = 3\n\n[[word]]\nname = \"east\"\nprime = 5\n",
            &[1],
        ),
        ("a.csv", "word,prime\nnorth,2\nsouth,3\neast,5\n", &[1]),
        ("a.csv", "\"prime\",\"word\"\r\n2,\"north\"\r\n3,south\r\n5,east", &[1]),
        ("A.CSV", "north,2\nsouth,3\neast,5\n", &[1]),
        // Doubled quotes inside quotes, and a quote inside a cell, keep
        // each row's cells in place.
        (
            "a.csv",
            "north,\"a\"\",b\",2\nsouth,plain,3\neast,\"c\"\",d\",5\n",
            &[1],
        ),
        ("a.csv", "north,a\"b,2\nsouth,c,3\neast,d,5\n", &[1]),
    ]);
}

#[test]
fn s48_data_that_is_not_such_a_table_passes() {
    for (path, text) in [
        // Two words only.
        ("a.json", r#"{"north": 2, "south": 3}"#),
        // A word paired with a number that is not prime: counts, not codes.
        (
            "a.json",
            r#"{"north": 2, "south": 3, "east": 5, "west": 4}"#,
        ),
        (
            "a.json",
            r#"{"north": 2, "south": 3, "east": 5, "west": 1}"#,
        ),
        (
            "a.json",
            r#"{"north": 2, "south": 3, "east": 5, "west": 0}"#,
        ),
        (
            "a.json",
            r#"{"north": 2, "south": 3, "east": 5, "west": -7}"#,
        ),
        (
            "a.json",
            r#"{"north": 2, "south": 3, "east": 5, "west": "9"}"#,
        ),
        (
            "a.json",
            r#"{"north": 2, "south": 3, "east": 5, "west": "0"}"#,
        ),
        (
            "a.json",
            r#"{"north": 2, "south": 3, "east": 5, "west": 99999999999999999999}"#,
        ),
        // Primes past the lattice's.
        ("a.json", r#"{"north": 1741, "south": 1747, "east": 1753}"#),
        // Not words: single letters, digits, marks, double spaces, ends.
        ("a.json", r#"{"a": 2, "b": 3, "c": 5}"#),
        ("a.json", r#"{"n1": 2, "s_2": 3, "e-3": 5}"#),
        ("a.json", r#"{"no  rth": 2, " south": 3, "east ": 5}"#),
        // Not integers: floats, strings with leading zeros or signs.
        ("a.json", r#"{"north": 2.0, "south": 3e0, "east": 5.5}"#),
        ("a.json", r#"{"north": "02", "south": "03", "east": "05"}"#),
        ("a.json", r#"{"north": "+2", "south": "+3", "east": "5 "}"#),
        // Words and primes in different slots.
        (
            "a.json",
            r#"[["north", 2], [3, "x", "south"], ["x", "east", 5]]"#,
        ),
        (
            "a.json",
            r#"[{"a": "north", "b": 2}, {"c": "south", "d": 3}, {"e": "east", "f": 5}]"#,
        ),
        // Words beside lists of primes.
        ("a.json", r#"{"north": [2], "south": [3], "east": [5]}"#),
        ("a.toml", "[x]\nnorth = 2\nsouth = 3\n[y]\neast = 5\n"),
        ("a.csv", "north,2\nsouth,4\neast,5\n"),
        ("a.csv", "north;2\nsouth;3\neast;5\n"),
        // A carriage return without a line feed is part of its cell.
        ("a.csv", "nor\rth,2\nsouth,3\neast,5\n"),
        // Not a data file.
        ("a.yaml", "north: 2\nsouth: 3\neast: 5\n"),
        ("a.md", "north,2\nsouth,3\neast,5\n"),
        ("json", "north,2\nsouth,3\neast,5\n"),
        ("", ""),
        ("a.json", "[]"),
        ("a.json", "\"north\""),
        ("a.csv", ""),
        ("a.toml", ""),
    ] {
        assert_eq!(found(path, text), Vec::<String>::new(), "{path}: {text}");
    }
    assert_eq!(TABLE_WORDS, 3);
}

#[test]
fn s48_a_wide_row_opens_slots_only_for_words_beside_integers() {
    let lattice = lattice_primes();
    let row = |n: usize, cell: &dyn Fn(usize) -> String| -> String {
        let cells: Vec<String> = (0..n).map(|k| format!("\"{}\"", cell(k))).collect();
        format!("[{}]", cells.join(","))
    };
    let case = |rows: &[String]| -> String {
        format!(
            "{{\"cases\":[{{\"name\":\"many\",\"input\":{{\"codes\":[{}]}}}}]}}",
            rows.join(",")
        )
    };
    // Rows of decimal strings, as vectors carry codes: no word, so no slot
    // of cells, however wide the row. The smaller row first, so a
    // quadratic reader fails here before the wider one can stall it.
    for n in [1_000, 10_000] {
        let text = case(&[row(n, &|k| (k % 50 + 2).to_string())]);
        assert!(found("a.json", &text).is_empty());
        let opened = slots("a.json", text.as_bytes(), &lattice);
        assert!(opened < 16, "{n} cells opened {opened} slots");
    }
    // One element with many string fields that are not words.
    let fields: Vec<String> = (0..2_000).map(|k| format!("\"f{k}\":\"{k}\"")).collect();
    let text = format!("[{{{}}}]", fields.join(","));
    assert!(slots("a.json", text.as_bytes(), &lattice) < 16);
    // Rows that mix words and integers: only the first ROW_CELLS cells of
    // each pair, words with integers.
    let mixed = |k: usize| {
        if k.is_multiple_of(2) {
            "north".to_owned()
        } else {
            "4".to_owned()
        }
    };
    let rows: Vec<String> = (0..3).map(|_| row(1_000, &mixed)).collect();
    let text = case(&rows);
    let opened = slots("a.json", text.as_bytes(), &lattice);
    assert!(opened <= ROW_CELLS * ROW_CELLS / 4 + 16, "{opened} slots");
    // A table in the first cells of wide rows is still found.
    let words = ["north", "south", "east", "west"];
    let rows: Vec<String> = words
        .iter()
        .zip([2, 3, 5, 7])
        .map(|(w, p)| {
            row(400, &|k| match k {
                0 => (*w).to_owned(),
                1 => p.to_string(),
                _ => "-".to_owned(),
            })
        })
        .collect();
    let text = format!("[{}]", rows.join(","));
    assert_eq!(
        found("a.json", &text),
        ["a.json:1: words mapped to lattice primes"]
    );
    // The count is exact: two words beside two integers open four slots,
    // the same four in every row, and a null, a boolean and a float open
    // none.
    let text = r#"[["north", 2, "south", 3, null, true, 1.5], ["east", 5, "west", 7]]"#;
    assert_eq!(slots("a.json", text.as_bytes(), &lattice), 4);
}

#[test]
fn s49_the_lattice_s_own_data_passes() {
    let table = r#"{"north": 2, "south": 3, "east": 5}"#;
    for path in [
        "crates/pneuma-lattice/data/words.json",
        "crates/pneuma-lattice/src/table.toml",
        "spikes/vectors/lattice.json",
    ] {
        assert!(found(path, table).is_empty(), "{path}");
    }
    for path in [
        "crates/pneuma-latticex/words.json",
        "crates/pneuma-walks/data/words.json",
        "spikes/vectors/lattice.json.bak.json",
        "x/spikes/vectors/lattice.json",
    ] {
        assert_eq!(found(path, table).len(), 1, "{path}");
    }
    // The lattice's vectors are such a table: at another path they fail.
    let vectors = common::read("spikes/vectors/lattice.json");
    assert!(!found("spikes/vectors/copy.json", &vectors).is_empty());
    let reasons: Vec<&str> = PRIMES_EXEMPT.iter().map(|(_, r)| *r).collect();
    assert!(reasons.iter().all(|r| !r.trim().is_empty()));
}

#[test]
fn s50_a_data_file_that_does_not_parse_fails() {
    assert_eq!(
        found("a.json", "{\n  \"north\": 2,\n  \"south\" 3\n}\n"),
        ["a.json:3: not JSON"]
    );
    assert_eq!(found("a.json", ""), ["a.json:1: not JSON"]);
    // A line break in a string, raw or after a backslash, stops it there.
    assert_eq!(found("a.json", "[\"a\nb\"]"), ["a.json:1: not JSON"]);
    assert_eq!(found("a.json", "[\"a\\\nb\"]"), ["a.json:1: not JSON"]);
    assert_eq!(
        found("a.toml", "north = 2\nsouth = = 3\n"),
        ["a.toml:2: not TOML"]
    );
    assert_eq!(
        primes("a.csv", b"north,\xff\n", &lattice_primes())
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["a.csv:0: not UTF-8"]
    );
    // Only data files are read.
    assert!(primes("a.txt", b"\xff", &lattice_primes()).is_empty());
}

#[test]
fn s50_json_is_read_as_the_standard_writes_it() {
    // Each is JSON exactly when serde_json reads it: the first six are.
    let mut json = 0;
    for text in [
        "{}",
        " [ ] ",
        "[1, -0, 0.5, 1e5, 1E+5, 1e-5, -12.5e3, true, false, null]",
        "{\"a\": {\"b\": [\"\\\"\\\\\\/\\b\\f\\n\\r\\t\\u00e9\\ud83d\\ude00\"]}}",
        "\t\r\n\"x\"\n",
        "18446744073709551616",
        "{,}",
        "[1,]",
        "{\"a\": 1,}",
        "01",
        "-01",
        "1.",
        ".5",
        "1e",
        "1e+",
        "-",
        "+1",
        "\"\\x\"",
        "\"open",
        "\"tab\there\"",
        "{\"a\" 1}",
        "[1 2]",
        "tru",
        "nul",
        "{} x",
        "{\"a\": 1}}",
        "\"\\u12\"",
        "\"\\u12G4\"",
        "{1: 2}",
        "[",
        "NaN",
        "'a'",
        "\u{feff}{}",
        "\"\\",
    ] {
        let standard = serde_json::from_str::<serde_json::Value>(text).is_ok();
        let read = found("a.json", text).is_empty();
        assert_eq!(read, standard, "{text:?}");
        json += usize::from(read);
    }
    assert_eq!(json, 6);
    // A lone surrogate, which serde_json refuses, reads as a replacement
    // character; one before a character that is not its pair, too.
    for text in ["\"\\ud800\"", "\"\\udc00x\"", "\"\\ud800\\u0041\""] {
        assert!(found("a.json", text).is_empty(), "{text}");
    }
    // A surrogate pair reads as its one character: three such words make
    // a table, and the escaped word is the word written out.
    tables(&[(
        "a.json",
        r#"{"\ud801\udc37x": 2, "\ud801\udc38x": 3, "\ud801\udc39x": 5}"#,
        &[1],
    )]);
    for (written, escaped) in [
        ("\u{10437}", "\\ud801\\udc37"),
        ("\u{1d400}", "\\ud835\\udc00"),
    ] {
        let same = format!("{{\"{written}x\": 2, \"{escaped}x\": 3, \"north\": 5}}");
        assert!(found("a.json", &same).is_empty(), "{same}");
    }
    // Escapes are read before words are.
    tables(&[(
        "a.json",
        r#"{"\u006eorth": 2, "s\u006futh": 3, "e\u0061st": 5}"#,
        &[1],
    )]);
    // Nesting, of arrays or objects, is followed to a depth of 256.
    let deep = |n: usize| format!("{}{}", "[".repeat(n), "]".repeat(n));
    assert!(found("a.json", &deep(257)).is_empty());
    assert_eq!(found("a.json", &deep(258)), ["a.json:1: not JSON"]);
    let deep = |n: usize| format!("{}1{}", "{\"a\": ".repeat(n), "}".repeat(n));
    assert!(found("a.json", &deep(256)).is_empty());
    assert_eq!(found("a.json", &deep(257)), ["a.json:1: not JSON"]);
}

#[test]
fn s51_the_lattice_primes_are_the_vectors_primes() {
    let vectors: serde_json::Value =
        serde_json::from_str(&common::read("spikes/vectors/lattice.json")).expect("JSON");
    let listed: Vec<u64> = vectors["primes"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|p| p.as_u64().expect("a prime"))
        .collect();
    let lattice: Vec<u64> = lattice_primes().into_iter().collect();
    assert_eq!(lattice, listed);
    assert_eq!(lattice.len(), LATTICE_PRIMES);
    assert_eq!((lattice[0], lattice[269]), (2, 1733));
}

#[test]
fn s51_a_run_reads_every_data_file_and_the_repository_passes() {
    let f = Fixture::empty();
    f.write("data/a.json", br#"{"north": 2, "south": 3, "east": 5}"#);
    f.write("data/b.csv", b"north,2\nsouth,3\neast,5\n");
    f.write("data/c.json", b"{\"bad\xff\": 2}");
    f.write(
        "crates/pneuma-lattice/words.json",
        br#"{"north": 2, "south": 3, "east": 5}"#,
    );
    let input = Input {
        root: &f.root,
        messages: None,
        cargo: None,
    };
    let found: Vec<String> = run_checks(&[Check::Primes], input)
        .expect("a run")
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        found,
        [
            "data/a.json:1: words mapped to lattice primes",
            "data/b.csv:1: words mapped to lattice primes",
            "data/c.json:0: not UTF-8",
        ]
    );
    let root = common::root();
    let input = Input {
        root: &root,
        messages: None,
        cargo: None,
    };
    assert!(run_checks(&[Check::Primes], input)
        .expect("the repository's run")
        .is_empty());
}
