//! A candidate is eligible only when every independent check holds.
//! Arithmetic is integer-only. Unknown inputs never imply a free route.
use axum::{http::StatusCode, Json};
use pneuma_rules::{compile, parse_toml, run, Atom};
use serde::Deserialize;
use serde_json::{json, Value};

const RULES: &str = include_str!("routing.toml");

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Candidate {
    admitted: bool,
    verified_task: bool,
    local: bool,
    local_only: bool,
    input_rate: u64,
    output_rate: u64,
    max_input: u64,
    max_output: u64,
    remaining: u64,
    context: u64,
    required: u64,
}

fn decision(c: &Candidate) -> Option<Value> {
    // Reserve the entire verified context at the higher rate. The context
    // limit must include both input and generated tokens.
    let reserve = u128::from(c.context)
        .checked_mul(u128::from(c.input_rate.max(c.output_rate)))?
        .div_ceil(1_000_000);
    let reserve = u64::try_from(reserve).ok()?;
    let checks = [
        ("admitted", c.admitted),
        ("verified-task", c.verified_task),
        (
            "within-rates",
            c.input_rate <= c.max_input && c.output_rate <= c.max_output,
        ),
        ("within-budget", reserve <= c.remaining),
        ("fits-context", c.required > 0 && c.context >= c.required),
        ("allows-disclosure", c.local || !c.local_only),
    ];
    let compiled = compile(parse_toml(RULES).ok()?).ok()?;
    let mut facts = compiled.facts();
    for (name, passed) in checks {
        if passed {
            facts.insert(Atom::new([name])).ok()?;
        }
    }
    let eligible = run(&facts).ok()?.held().contains(&Atom::new(["eligible"]));
    Some(json!({ "eligible": eligible, "reserve": reserve }))
}

pub(super) async fn check(Json(input): Json<Candidate>) -> Result<Json<Value>, StatusCode> {
    decision(&input)
        .map(Json)
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_constraint_is_required_and_fractional_cost_rounds_up() {
        let set = parse_toml(RULES).expect("valid rules");
        compile(set).expect("checked rules");
        let mut data = json!({
            "admitted":true, "verifiedTask":true, "local":true, "localOnly":true,
            "inputRate":10, "outputRate":20, "maxInput":10, "maxOutput":20,
            "remaining":1, "context":2048, "required":2048
        });
        let decide = |v: &Value| {
            decision(&serde_json::from_value(v.clone()).expect("fixture")).expect("rules")
        };
        assert_eq!(decide(&data), json!({"eligible":true,"reserve":1}));
        for (field, value) in [
            ("admitted", json!(false)),
            ("verifiedTask", json!(false)),
            ("local", json!(false)),
            ("inputRate", json!(11)),
            ("outputRate", json!(21)),
            ("remaining", json!(0)),
            ("required", json!(2049)),
            ("required", json!(0)),
        ] {
            let mut invalid = data.clone();
            invalid[field] = value;
            assert_eq!(decide(&invalid)["eligible"], false, "{field}");
        }
        data["remaining"] = json!(0);
        data["inputRate"] = json!(0);
        data["outputRate"] = json!(0);
        assert_eq!(decide(&data)["eligible"], true);
        assert!(pneuma_rules::check(&parse_toml(RULES).expect("valid")).is_empty());
    }
}
