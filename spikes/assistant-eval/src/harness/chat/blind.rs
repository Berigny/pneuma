//! Development-only source diagnostic. All inputs are synthetic visible turns.
//! This measures proposal reach at a single cut, with no elapsed-period claim.
use super::*;

/// Capture human statements as prompts. The fixed acknowledgements never
/// echo them. Return zero-based prompt positions, never answer text.
pub fn visible_prompts(
    questions: &[&str],
    statements: &[String],
) -> Result<Vec<Vec<usize>>, HarnessError> {
    if statements.is_empty() {
        return Ok(vec![vec![]; questions.len()]);
    }
    let mut chat = Chat::with_turns(statements.len())?;
    for (i, statement) in statements.iter().enumerate() {
        chat.capture_turn(i, statement, "Noted.", i + 1 == statements.len())?;
    }
    questions
        .iter()
        .map(|question| lookup(&chat, question, statements))
        .collect()
}

// Query arms share a history but no verification results.
fn lookup(chat: &Chat, question: &str, statements: &[String]) -> Result<Vec<usize>, HarnessError> {
    let vault = chat.arm.vault()?;
    let cut = chat.arm.state.head();
    if chat.arm.index.seq() != cut || chat.prompts.seq() != cut {
        return Err(bad("recall", "inconsistent cut"));
    }
    let mut query = Query::new(question);
    query.limit = pneuma_recall::LIMIT;
    let result = pair_recall(
        &chat.arm.index,
        &chat.prompts,
        &chat.arm.state,
        vault,
        &query,
        &chat.arm.caller,
        ts(START + 10 * (statements.len() as u64 + 1)),
    )
    .map_err(fail("recall"))?
    .map_err(|_| bad("recall", "refused"))?;
    let mut positions = vec![];
    for prompt in result.pairs.iter().filter_map(source_prompt) {
        if !prompt.person || prompt.terms == 0 || prompt.graded.is_none() {
            continue;
        }
        let position = chat
            .turns
            .get(&prompt.record)
            .and_then(|p| p.checked_sub(1))
            .ok_or_else(|| bad("recall", "missing turn"))?;
        let original = statements
            .get(position)
            .ok_or_else(|| bad("recall", "missing statement"))?;
        // Capture already counted this transcript. Recheck without counting it twice.
        if vault.witness_of(&prompt.record) != Some(vault.witness_hash(original.as_bytes())) {
            return Err(bad("recall", "mismatched transcript"));
        }
        if !positions.contains(&position) {
            positions.push(position);
        }
    }
    Ok(positions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_checked_prompt_can_nominate_its_position() -> Result<(), HarnessError> {
        let rows = vec!["Quartz tag is violet.".into(), "Cedar tag is jade.".into()];
        let queries = ["Quartz", "Cedar", "Noted", "Quartz"];
        let got = visible_prompts(&queries, &rows)?;
        assert_eq!(got, vec![vec![0], vec![1], vec![], vec![0]]);
        assert_eq!(
            visible_prompts(&queries, &[])?,
            vec![Vec::<usize>::new(); 4]
        );
        Ok(())
    }
}
