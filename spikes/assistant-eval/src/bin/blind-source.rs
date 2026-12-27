//! Pipe for a single synthetic, already filtered development history.
use pneuma_assistant_eval::harness::chat::blind::visible_prompts;
use std::io::{self, Read, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let mut fields = input.split('\0');
    let count: usize = fields.next().ok_or("missing count")?.parse()?;
    if !(1..=3).contains(&count) {
        return Err("invalid number of queries".into());
    }
    let questions: Vec<_> = fields.by_ref().take(count).collect();
    let turns: Vec<_> = fields.map(str::to_owned).collect();
    if questions.len() != count
        || questions.iter().any(|q| q.is_empty())
        || turns.len() > 500
        || turns.iter().any(String::is_empty)
    {
        return Err("invalid synthetic history".into());
    }
    let mut out = io::stdout().lock();
    for positions in visible_prompts(&questions, &turns)? {
        writeln!(out, "{positions:?}")?;
    }
    Ok(())
}
