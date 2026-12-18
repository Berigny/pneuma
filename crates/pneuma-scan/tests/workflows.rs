//! Case J45 of the CI contract (`docs/contracts/ci.md`, section 10): each
//! tool's own tests stay in their job. The tools' rules keep one another's
//! steps, but a change that drops them all at once would leave no rule
//! running; `cargo test`, which the `rust`, `stable` and `no-network` jobs
//! run, reads the workflows here as well.

mod common;

const CI: &str = ".github/workflows/ci.yml";
const MUTANTS: &str = ".github/workflows/mutants.yml";

/// Each workflow, job and the command of its step that runs a tool's tests,
/// as `GUARDS` in `tools/toolchain.py` lists them.
const GUARDS: [(&str, &str, &str); 4] = [
    (
        CI,
        "rust",
        "python3 -I tools/test_report.py run python3 -B -m unittest discover -s tools/tests -t tools -p test_toolchain.py -v",
    ),
    (
        CI,
        "no-network",
        "python3 -I tools/test_report.py run python3 -B -m unittest discover -s tools/tests -t tools -p test_no_network.py -v",
    ),
    (
        CI,
        "vectors",
        "python3 -I tools/test_report.py run python3 -B -m unittest discover -s tools/ref/tests -t tools -v",
    ),
    (
        MUTANTS,
        "hand-mutants",
        "python3 -B -m unittest discover -s tools/tests -t tools -p test_hand_mutants.py -v",
    ),
];

/// The keys that skip a step or a job, let it fail softly, or run its
/// command somewhere else.
const SOFT: [&str; 3] = ["if", "continue-on-error", "shell"];

/// The lines of job `name` in a workflow: from `  name:` to the next line
/// indented two spaces or less.
fn job<'t>(text: &'t str, name: &str) -> Vec<&'t str> {
    let mut lines = text.lines().skip_while(|l| *l != format!("  {name}:"));
    let Some(first) = lines.next() else {
        return Vec::new();
    };
    let rest = lines.take_while(|l| {
        let indent = l.len() - l.trim_start().len();
        l.trim().is_empty() || l.trim_start().starts_with('#') || indent > 2
    });
    std::iter::once(first).chain(rest).collect()
}

/// The key a line of a job gives at `indent` spaces, a step's dash read as
/// a space.
fn key_at(line: &str, indent: usize) -> Option<String> {
    let line = line.replacen("- ", "  ", 1);
    let rest = line.get(indent..)?;
    if rest.starts_with(' ') || !rest.contains(':') {
        return None;
    }
    rest.split(':').next().map(str::to_owned)
}

/// The problems with the step of job `name` in the workflow at `path`,
/// holding `text`, that runs `run`: none when exactly one step runs it,
/// with no key of `SOFT`, in a job with no `if` and no `continue-on-error`.
fn problems(path: &str, text: &str, name: &str, run: &str) -> Vec<String> {
    let lines = job(text, name);
    if lines.is_empty() {
        return vec![format!("{path}: no job {name}")];
    }
    let mut out: Vec<String> = lines
        .iter()
        .filter_map(|l| key_at(l, 4))
        .filter(|k| SOFT[..2].contains(&k.as_str()))
        .map(|k| format!("{path}: job {name} has {k}"))
        .collect();
    // Each step, from its dash to the next.
    let mut steps: Vec<Vec<&str>> = Vec::new();
    for line in &lines {
        if line.starts_with("      - ") {
            steps.push(vec![line]);
        } else if let Some(step) = steps.last_mut() {
            step.push(line);
        }
    }
    let wanted = format!("run: {run}");
    let found: Vec<&Vec<&str>> = steps
        .iter()
        .filter(|s| s.iter().any(|l| l.replacen("- ", "  ", 1).trim() == wanted))
        .collect();
    if found.len() != 1 {
        out.push(format!(
            "{path}: {} steps of job {name} run {run}, not one",
            found.len()
        ));
        return out;
    }
    for key in found[0].iter().filter_map(|l| key_at(l, 8)) {
        if SOFT.contains(&key.as_str()) {
            out.push(format!(
                "{path}: job {name}: the step that runs {run} has {key}"
            ));
        }
    }
    out
}

#[test]
fn j45_each_tool_s_tests_run_in_their_job() {
    for (path, name, run) in GUARDS {
        assert_eq!(
            problems(path, &common::read(path), name, run),
            Vec::<String>::new()
        );
    }
    // The list is the toolchain rules' own, each job and its tests named
    // there too (J43 pins that list entry by entry).
    let rules = common::read("tools/toolchain.py");
    for (_, name, run) in GUARDS {
        let tests = run
            .split(' ')
            .rev()
            .find(|w| w.ends_with(".py") || w.ends_with("/tests"));
        assert!(rules.contains(&format!("\"{name}\"):")), "{name}");
        assert!(tests.is_some_and(|t| rules.contains(t)), "{run}");
    }
}

#[test]
fn j45_a_tool_s_tests_dropped_or_softened_fail() {
    for (path, name, run) in GUARDS {
        let text = common::read(path).replace("\r\n", "\n");
        let line = format!("        run: {run}\n");
        assert_eq!(text.matches(&line).count(), 1, "{path} {name}");
        let at = text.find(&line).unwrap_or(0);
        let fails = |planted: &str, piece: &str| {
            let found = problems(path, planted, name, run);
            assert!(
                found.iter().any(|p| p.contains(piece)),
                "{piece}: {found:?}"
            );
        };
        fails(&text.replace(&line, ""), "0 steps");
        fails(&text.replace(&line, &line.replace(" -v", "")), "0 steps");
        fails(
            &text.replace(&format!("  {name}:\n"), &format!("  {name}-later:\n")),
            "no job",
        );
        for key in ["if: false", "continue-on-error: true", "shell: sh {0}"] {
            let planted = format!("{}        {key}\n{}", &text[..at], &text[at..]);
            let soft = key.split(':').next().unwrap_or(key);
            fails(&planted, &format!("has {soft}"));
        }
        for key in ["if: false", "continue-on-error: true"] {
            let header = format!("  {name}:\n");
            let planted = text.replace(&header, &format!("{header}    {key}\n"));
            let soft = key.split(':').next().unwrap_or(key);
            fails(&planted, &format!("job {name} has {soft}"));
        }
    }
}
