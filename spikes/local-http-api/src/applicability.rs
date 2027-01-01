//! Decide present applicability of checked checkout observations.
use pneuma_rules::{compile, parse_toml, run as run_rules, Atom, Compiled};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{self, Read, Write};

const RULES: &str = include_str!("applicability.toml");
const MAX_BYTES: usize = 128 * 1024;
const MAX_ROWS: usize = 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observation {
    kind: String,
    dirty: bool,
    blocked: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Decision<'a> {
    state: String,
    reason: String,
    rule_version: &'a str,
    resolve: String,
}

fn invalid(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

fn decide<'a>(rules: &'a Compiled, observation: &Observation) -> io::Result<Decision<'a>> {
    let mut facts = rules.facts();
    facts
        .insert(Atom::new([
            "checkout",
            observation.kind.as_str(),
            if observation.blocked {
                "blocked"
            } else {
                "clear"
            },
            if observation.dirty { "dirty" } else { "clean" },
        ]))
        .map_err(|_| invalid("Invalid checkout observation"))?;
    let held = run_rules(&facts)
        .map_err(|_| io::Error::other("Applicability could not be decided"))?
        .held();
    let mut outcomes = held
        .iter()
        .filter(|atom| atom.predicate() == "applicability");
    let Some([state, reason, resolve]) = outcomes.next().map(Atom::args) else {
        return Err(io::Error::other("Missing applicability decision"));
    };
    if outcomes.next().is_some() {
        return Err(io::Error::other("Conflicting applicability decisions"));
    }
    Ok(Decision {
        state: state.clone(),
        reason: reason.clone(),
        rule_version: rules.id(),
        resolve: resolve.clone(),
    })
}

fn run_pipe(input: impl Read, mut output: impl Write) -> io::Result<()> {
    let mut bytes = Vec::new();
    input.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BYTES {
        return Err(invalid("Applicability request exceeds byte limit"));
    }

    // Check the array and object shapes before decoding the original bytes
    // into fields, where duplicate or unknown keys are refused.
    let shape: Value =
        serde_json::from_slice(&bytes).map_err(|_| invalid("Invalid applicability JSON"))?;
    if !shape
        .as_array()
        .is_some_and(|rows| rows.len() <= MAX_ROWS && rows.iter().all(Value::is_object))
    {
        return Err(invalid("Expected a bounded array of checkout objects"));
    }
    let observations: Vec<Observation> =
        serde_json::from_slice(&bytes).map_err(|_| invalid("Invalid checkout observation"))?;
    let rules =
        parse_toml(RULES).map_err(|_| io::Error::other("Invalid applicability rule text"))?;
    let rules = compile(rules).map_err(|_| io::Error::other("Invalid applicability rules"))?;
    let decisions = observations
        .iter()
        .map(|observation| decide(&rules, observation))
        .collect::<io::Result<Vec<_>>>()?;
    serde_json::to_writer(&mut output, &decisions).map_err(io::Error::other)?;
    output.write_all(b"\n")?;
    output.flush()
}

/// Read one bounded batch of checkout observations and write its ordered decisions.
///
/// # Errors
///
/// Refuses malformed input, invalid or inconclusive rules, and I/O failures.
#[expect(
    clippy::disallowed_methods,
    reason = "The dedicated checkout command owns this private output pipe"
)]
pub fn run() -> io::Result<()> {
    run_pipe(io::stdin().lock(), io::stdout().lock())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applicability_pipe_preserves_order_and_exact_output_fields() {
        let input = br#"[
            {"kind":"restored","dirty":true,"blocked":false},
            {"kind":"unknown","dirty":true,"blocked":true},
            {"kind":"unchanged","dirty":true,"blocked":false},
            {"kind":"unlinked","dirty":true,"blocked":false}
        ]"#;
        let version = "pneuma-rules-project-applicability/0";
        let mut output = Vec::new();
        run_pipe(&input[..], &mut output).expect("checked decisions");
        assert_eq!(
            serde_json::from_slice::<Value>(&output).expect("JSON"),
            serde_json::json!([
                {"state":"review","reason":"restored","ruleVersion":version,"resolve":"review-restoration"},
                {"state":"blocked","reason":"conflict-or-scope","ruleVersion":version,"resolve":"resolve-blocker"},
                {"state":"review","reason":"dirty","ruleVersion":version,"resolve":"review-working-changes"},
                {"state":"insufficient","reason":"unlinked","ruleVersion":version,"resolve":"link-inputs"}
            ])
        );
    }

    #[test]
    fn applicability_pipe_refuses_invalid_batches_without_partial_output() {
        for input in [
            r#"{"kind":"unchanged","dirty":false,"blocked":false}"#,
            r#"[["unchanged",false,false]]"#,
            r#"[{"kind":"unchanged","dirty":false}]"#,
            r#"[{"kind":"unchanged","dirty":0,"blocked":false}]"#,
            r#"[{"kind":"unchanged","dirty":false,"blocked":false,"extra":true}]"#,
            r#"[{"kind":"unchanged","kind":"moved","dirty":false,"blocked":false}]"#,
            r#"[{"kind":"unchanged","dirty":false,"blocked":false}, {"kind":"other","dirty":false,"blocked":false}]"#,
            r#"[] []"#,
        ] {
            let mut output = Vec::new();
            assert!(run_pipe(input.as_bytes(), &mut output).is_err(), "{input}");
            assert!(output.is_empty());
        }
        let mut output = Vec::new();
        let row = r#"{"kind":"unchanged","dirty":false,"blocked":false}"#;
        let too_many = format!("[{}{row}]", format!("{row},").repeat(MAX_ROWS));
        assert!(run_pipe(too_many.as_bytes(), &mut output).is_err());
        assert!(run_pipe(&vec![b' '; MAX_BYTES + 1][..], &mut output).is_err());
        assert!(output.is_empty());
        run_pipe(&b"[]"[..], &mut output).expect("empty batch");
        assert_eq!(output, b"[]\n");
    }
}
