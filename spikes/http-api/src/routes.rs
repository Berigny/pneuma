//! The routes: each one builds one of the thin server's calls.

use pneuma_mcp_thin::held::Call;
use serde::de::DeserializeOwned;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Capture {
    session_id: String,
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recall {
    query: String,
    place: Option<String>,
    includes: Option<String>,
    cites: Option<String>,
    limit: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Handover {
    expected_pin: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reconcile {
    left: String,
    right: String,
}

fn json<T: DeserializeOwned>(body: &[u8]) -> Result<T, u16> {
    serde_json::from_slice(body).map_err(|_| 400)
}

/// The call a request asks for, or the status that refuses it.
pub fn route(method: &str, path: &str, body: &[u8]) -> Result<Call, u16> {
    let parts: Vec<&str> = match path.strip_prefix("/v1/") {
        Some(rest) => rest.split('/').collect(),
        None => return Err(404),
    };
    let want = |m: &str| if method == m { Ok(()) } else { Err(405u16) };
    match parts.as_slice() {
        ["captures"] => {
            want("POST")?;
            let a: Capture = json(body)?;
            Ok(Call::Capture {
                session_id: a.session_id,
                text: a.text,
            })
        }
        ["recall"] => {
            want("POST")?;
            let a: Recall = json(body)?;
            Ok(Call::Recall {
                query: a.query,
                place: a.place,
                includes: a.includes,
                cites: a.cites,
                limit: a.limit,
            })
        }
        ["records", id] if !id.is_empty() => {
            want("GET")?;
            Ok(Call::Get {
                record: (*id).to_string(),
            })
        }
        ["records", id, "why"] if !id.is_empty() => {
            want("GET")?;
            Ok(Call::Why {
                record: (*id).to_string(),
            })
        }
        ["records", id, "handover"] if !id.is_empty() => {
            want("POST")?;
            let a: Handover = json(body)?;
            Ok(Call::Handover {
                record: (*id).to_string(),
                expected_pin: a.expected_pin,
            })
        }
        ["reconcile"] => {
            want("POST")?;
            let a: Reconcile = json(body)?;
            Ok(Call::Compare {
                left: a.left,
                right: a.right,
            })
        }
        ["verify"] => {
            want("GET")?;
            Ok(Call::Verify)
        }
        _ => Err(404),
    }
}
