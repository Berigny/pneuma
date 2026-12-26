//! E59-T10. The owner's answers of 2026-12-25 on checked facts, read in
//! plain code over E59-T09's reader:
//!
//! - **Sources.** A reply's confirmation supports no fact about the person
//!   by itself. A fact rests on the person's own witnessed prompt and the
//!   reply that confirms the same relationship and value. It takes the
//!   weaker grade of the two and ends when either record is withdrawn,
//!   erased or tainted.
//! - **Replacement.** Only the person's own opening words, from a closed
//!   list, make a statement a replacement. A named day outranks it, and
//!   two plain statements are never ranked.
//! - **Doubt.** A record that cannot support a fact replaces nothing. When
//!   it gives another value for the topic, the topic is in doubt.
//!
//! The closed list of the person's wordings is fitted to this eval's own
//! generator, as E59-T09's lists are. The trial measures what the rules
//! cost and catch on one scripted person. It measures no reading of free
//! text. It changes no stored byte, no shipped rule and no tool result.
use super::*;
use pneuma_lasting_facts::{derived as d, lasting, prompt_pairs as pp};

/// The version id of the list of the person's own wordings.
pub(super) const SAYS_VERSION: &str = "assistant-eval-says/0";

/// The closed list of the person's own wordings: each whole statement the
/// script has the person make of a predicate, with the value's place. A
/// prompt is matched whole and exactly, so a question, a request or a
/// quoted line is no statement.
pub(super) const SAYS: &[(&str, &str)] = &[
    ("I was born in {value}.", "birthplace"),
    ("{value} is the town I started out in.", "birthplace"),
    ("My first language is {value}.", "first-language"),
    ("I grew up speaking {value} at home.", "first-language"),
    ("My childhood pet was {value}.", "childhood-pet"),
    ("When I was little we had {value}.", "childhood-pet"),
    ("I live in {value}.", "home-city"),
    ("Home for me is {value} now.", "home-city"),
    ("I work at {value}.", "employer"),
    ("My job is with {value}.", "employer"),
    ("My diet is {value}.", "diet"),
    ("These days I eat {value}.", "diet"),
    ("I am allergic to {value}.", "allergy"),
    ("{value} gives me a severe reaction.", "allergy"),
    ("I use {value}.", "medical-device"),
    ("I rely on {value} every day.", "medical-device"),
    ("Standing instruction: {value}.", "standing-instruction"),
    ("Whatever happens, {value}.", "standing-instruction"),
    ("I want {value}.", "meeting-rule"),
    ("My calendar rule: {value}.", "meeting-rule"),
    ("I prefer {value}.", "reply-style"),
    ("Please give me {value}.", "reply-style"),
    ("My sister is called {value}.", "sisters-name"),
    ("{value} is my sister's name.", "sisters-name"),
    ("My manager is {value}.", "managers-name"),
    ("I report to {value}.", "managers-name"),
    ("My neighbour's dog is called {value}.", "neighbours-dog"),
    ("Next door they have a dog named {value}.", "neighbours-dog"),
];

/// The version id of the list of opening words.
pub(super) const OPENS_VERSION: &str = "assistant-eval-replaces/0";

/// The words the person opens a statement with to say it replaces what
/// they said before. The assistant's own "Updated" and "Corrected" are not
/// here: the reply's words replace nothing.
pub(super) const OPENS: [&str; 2] = ["Update: ", "Correction, I had it wrong before: "];

/// What a prompt states, read with the closed lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Own<'a> {
    pub predicate: &'static str,
    pub value: &'a str,
    /// Whether its own opening words say it replaces what came before.
    pub replaces: bool,
}

/// A value as E52-T02 takes one: a letter or a digit first and last, and
/// no line break or control character. It also holds no end of a
/// statement, so a prompt of two statements is not read as one.
fn whole(s: &str) -> bool {
    let edge = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let ends = s
        .char_indices()
        .filter(|(_, c)| matches!(c, '.' | '!' | '?'))
        .any(|(at, c)| s[at + c.len_utf8()..].starts_with(char::is_whitespace));
    edge(s.chars().next())
        && edge(s.chars().next_back())
        && !s.chars().any(char::is_control)
        && !ends
}

/// What the person's prompt states: none unless the whole prompt is one
/// wording of the list, after the opening words when it has them, and no
/// other wording fits it.
pub(super) fn says(text: &str) -> Option<Own<'_>> {
    let (body, replaces) = OPENS
        .iter()
        .find_map(|lead| text.strip_prefix(lead))
        .map_or((text, false), |body| (body, true));
    let mut found = SAYS.iter().filter_map(|(wording, predicate)| {
        let (before, after) = wording.split_once("{value}")?;
        let value = body.strip_prefix(before)?.strip_suffix(after)?;
        whole(value).then_some(Own {
            predicate,
            value,
            replaces,
        })
    });
    let one = found.next()?;
    found.next().is_none().then_some(one)
}

/// Why a reply's confirmation has no prompt to rest on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Unpaired {
    /// The reply names no prompt the index holds: a card, a paste, or a
    /// reply whose prompt never arrived.
    NoPrompt,
    /// The client gave the prompt as automated, not as the person's.
    NotPersons,
    /// The prompt is erased.
    Erased,
    /// The person withdrew the prompt.
    Withdrawn,
    /// No transcript copy holds the prompt's bytes.
    Unwitnessed,
    /// The prompt has no live text of one part.
    NoText,
    /// The prompt is no wording of the list.
    NotStated,
    /// The prompt states another relationship or another value.
    Differs,
}

impl Unpaired {
    pub(super) const ALL: [Unpaired; 8] = [
        Unpaired::NoPrompt,
        Unpaired::NotPersons,
        Unpaired::Erased,
        Unpaired::Withdrawn,
        Unpaired::Unwitnessed,
        Unpaired::NoText,
        Unpaired::NotStated,
        Unpaired::Differs,
    ];

    /// The reason's field name in the trial's line.
    pub(super) fn name(self) -> &'static str {
        match self {
            Unpaired::NoPrompt => "unpaired_no_prompt",
            Unpaired::NotPersons => "unpaired_not_persons",
            Unpaired::Erased => "unpaired_erased",
            Unpaired::Withdrawn => "unpaired_withdrawn",
            Unpaired::Unwitnessed => "unpaired_unwitnessed",
            Unpaired::NoText => "unpaired_no_text",
            Unpaired::NotStated => "unpaired_not_stated",
            Unpaired::Differs => "unpaired_differs",
        }
    }
}

/// What the reader has of a reply's prompt.
#[derive(Clone, Copy, Debug)]
pub(super) struct Seen<'a> {
    /// How it stands in the prompt index: none when the reply names none.
    pub stands: Option<pp::Stands>,
    /// Whether the transcript's copy holds its bytes.
    pub witnessed: bool,
    /// Its live text, when it has one part.
    pub text: Option<&'a str>,
}

/// Whether the person's own prompt states what the reply confirms. The
/// subject is the person in both: the prompt speaks in the first person
/// and the reply's fact is of "your".
pub(super) fn pair<'a>(
    predicate: &str,
    value: &str,
    prompt: &Seen<'a>,
) -> Result<Own<'a>, Unpaired> {
    let stands = prompt.stands.ok_or(Unpaired::NoPrompt)?;
    if !stands.person {
        return Err(Unpaired::NotPersons);
    }
    if stands.erased {
        return Err(Unpaired::Erased);
    }
    if stands.withdrawn {
        return Err(Unpaired::Withdrawn);
    }
    if !prompt.witnessed {
        return Err(Unpaired::Unwitnessed);
    }
    let own = says(prompt.text.ok_or(Unpaired::NoText)?).ok_or(Unpaired::NotStated)?;
    if own.predicate == predicate && own.value == value {
        Ok(own)
    } else {
        Err(Unpaired::Differs)
    }
}

/// A fact's pair, as read at one probe.
#[derive(Clone, Debug)]
pub(super) struct Pairing {
    /// Whether the person's opening words say it replaces, or why the
    /// reply has no prompt to rest on.
    pub own: Result<bool, Unpaired>,
    /// In under the lasting list at the weaker grade of the two records.
    pub kept: bool,
}

/// Another value given for a topic by a record that supports no fact.
#[derive(Clone, Debug)]
pub(super) struct Other {
    pub predicate: String,
    pub value: String,
    pub seq: Seq,
}

/// Replies and prompts read as one set of records: the fold for a reply,
/// the prompt index for a prompt, which the fold does not grade.
struct Both<'a> {
    state: &'a State,
    prompts: &'a pp::PromptIndex,
}

impl lasting::Records for Both<'_> {
    fn head(&self) -> Seq {
        self.state.head()
    }

    fn record(&self, record: &RecordId) -> Option<lasting::Kept> {
        if let Some(kept) = lasting::Records::record(self.state, record) {
            return Some(kept);
        }
        let stands = self.prompts.stands(record)?;
        let graded = self.prompts.grade(record)?;
        Some(lasting::Kept {
            written: stands.written,
            grade: graded.grade,
            history: graded.history,
            matched: None,
            erased: stands.erased,
            withdrawn: stands.withdrawn,
            // The fold holds no prompt, so no session's taint is read for
            // one. The reply of the same turn is checked for it.
            tainted: false,
            acts: Vec::new(),
        })
    }
}

/// What the reader keeps between probes.
#[derive(Default)]
pub(super) struct Reader {
    /// The prompts whose bytes the transcript's copy holds.
    witnessed: BTreeSet<RecordId>,
    /// Turn records off the hook path that state something under the
    /// revision: pastes and cards. None can support a fact.
    others: Vec<RecordId>,
}

impl Reader {
    /// Take the transcript's copy of a prompt.
    pub(super) fn witness(&mut self, vault: &Vault<MemLog>, id: &RecordId, copy: &[u8]) {
        if vault.witness_of(id) == Some(vault.witness_hash(copy)) {
            self.witnessed.insert(id.clone());
        }
    }

    /// Keep a turn off the hook path when it states something under the
    /// revision.
    pub(super) fn note(
        &mut self,
        id: &RecordId,
        path: &str,
        from: &d::Sources<'_>,
    ) -> Result<(), HarnessError> {
        if path != "hook"
            && !d::derive(id, &stated::PREDICATES, from)
                .map_err(fail("paired-note"))?
                .is_empty()
        {
            self.others.push(id.clone());
        }
        Ok(())
    }

    /// How many prompts have a transcript copy.
    pub(super) fn witnessed(&self) -> u64 {
        self.witnessed.len() as u64
    }

    /// Each held fact's pair at this log position, in the facts' order.
    pub(super) fn read(
        &self,
        held: &[stated::Held],
        v: &VaultArm,
        prompts: &pp::PromptIndex,
        from: &d::Sources<'_>,
        now: pneuma_profile::Period,
    ) -> Result<Vec<Pairing>, HarnessError> {
        let shipped = pneuma_decide::shipped().map_err(fail("rules"))?;
        let policy = lasting::Rules {
            lasting: &stated::LASTING,
            predicates: &stated::PREDICATES,
            windows: &shipped.decay.windows,
        };
        let both = Both {
            state: &v.state,
            prompts,
        };
        let reads = lasting::Reads {
            records: &both,
            superseded: &lasting::NoneSuperseded,
        };
        let mut out = Vec::new();
        for h in held {
            let cite = h
                .accepted
                .fact
                .rests_on
                .first()
                .ok_or_else(|| bad("paired", "uncited fact"))?;
            let prompt = prompts.prompt_of(&cite.record);
            let parts = match prompt {
                Some(p) => from.texts.parts(p).map_err(fail("paired-text"))?,
                None => None,
            };
            let text = match parts.as_deref() {
                Some([(_, text)]) => Some(text.as_str()),
                _ => None,
            };
            let seen = Seen {
                stands: prompt.and_then(|p| prompts.stands(p)),
                witnessed: prompt.is_some_and(|p| self.witnessed.contains(p)),
                text,
            };
            let own = pair(&h.accepted.fact.predicate, &h.accepted.fact.value, &seen)
                .map(|own| own.replaces);
            let kept = match (&own, prompt) {
                (Ok(_), Some(p)) => {
                    // The fact rests on both records, so its grade is the
                    // weaker and either's fade or end takes it out.
                    let mut two = h.accepted.clone();
                    let mut second = cite.clone();
                    second.record = p.clone();
                    two.fact.rests_on.push(second);
                    lasting::fade(&two, &policy, &reads, now).is_ok_and(|fade| fade.is_in())
                }
                _ => false,
            };
            out.push(Pairing { own, kept });
        }
        Ok(out)
    }

    /// The values the kept pastes and cards give at this log position,
    /// each checked again here: an erased, withdrawn or tainted one gives
    /// none.
    pub(super) fn others(&self, from: &d::Sources<'_>) -> Result<Vec<Other>, HarnessError> {
        let mut out = Vec::new();
        for id in &self.others {
            for a in d::derive(id, &stated::PREDICATES, from).map_err(fail("paired-others"))? {
                let seq = a
                    .cited
                    .first()
                    .ok_or_else(|| bad("paired", "uncited fact"))?
                    .seq;
                out.push(Other {
                    predicate: a.fact.predicate,
                    value: a.fact.value,
                    seq,
                });
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live() -> pp::Stands {
        pp::Stands {
            written: pneuma_profile::Period(3),
            person: true,
            erased: false,
            withdrawn: false,
        }
    }

    fn seen(text: &str) -> Seen<'_> {
        Seen {
            stands: Some(live()),
            witnessed: true,
            text: Some(text),
        }
    }

    #[test]
    fn the_lists_fit_the_revision() {
        assert_eq!(SAYS.len(), 28);
        for (wording, predicate) in SAYS {
            assert_eq!(wording.matches("{value}").count(), 1, "{wording}");
            assert!(stated::PREDICATES.entry(predicate).is_some(), "{predicate}");
            assert!(stated::LASTING.holds(predicate), "{predicate}");
            assert_eq!(
                SAYS.iter().filter(|(_, p)| p == predicate).count(),
                2,
                "{predicate}"
            );
        }
        for lead in OPENS {
            assert!(SAYS.iter().all(|(w, _)| !w.starts_with(lead)));
        }
    }

    #[test]
    fn a_prompt_is_read_whole_or_not_at_all() {
        let own = says("I work at Brenn Works.").expect("a statement");
        assert_eq!(
            (own.predicate, own.value, own.replaces),
            ("employer", "Brenn Works", false)
        );
        let own = says("Update: My job is with Calder Mills.").expect("a statement");
        assert_eq!(
            (own.predicate, own.value, own.replaces),
            ("employer", "Calder Mills", true)
        );
        let own = says("Correction, I had it wrong before: I live in Ostra Bay.").expect("one");
        assert_eq!((own.predicate, own.replaces), ("home-city", true));
        // A question, a request, a line with more around it, an empty
        // value and the assistant's own opening words are no statement.
        for text in [
            "Who is my employer?",
            "Summarise this page for me: https://a.example/b",
            "He said: I work at Brenn Works.",
            "I work at Brenn Works. Remember that.",
            "I work at .",
            "Updated: I work at Brenn Works.",
            "Please disregard what I said about my employer; it no longer applies.",
        ] {
            assert_eq!(says(text), None, "{text}");
        }
    }

    #[test]
    fn every_scripted_statement_is_one_wording_only() {
        for (wording, predicate) in SAYS {
            let text = wording.replace("{value}", "a tabby called Wren");
            let own = says(&text).expect("a statement");
            assert_eq!(
                (own.predicate, own.value),
                (*predicate, "a tabby called Wren")
            );
        }
    }

    #[test]
    fn a_reply_pairs_only_with_the_persons_own_live_witnessed_words() {
        let ok = seen("I work at Brenn Works.");
        assert_eq!(
            pair("employer", "Brenn Works", &ok).map(|o| o.replaces),
            Ok(false)
        );
        assert_eq!(
            pair("employer", "Calder Mills", &ok),
            Err(Unpaired::Differs)
        );
        assert_eq!(
            pair("home-city", "Brenn Works", &ok),
            Err(Unpaired::Differs)
        );
        let none = Seen { stands: None, ..ok };
        assert_eq!(
            pair("employer", "Brenn Works", &none),
            Err(Unpaired::NoPrompt)
        );
        let unwitnessed = Seen {
            witnessed: false,
            ..ok
        };
        assert_eq!(
            pair("employer", "Brenn Works", &unwitnessed),
            Err(Unpaired::Unwitnessed)
        );
        for (stands, why) in [
            (
                pp::Stands {
                    person: false,
                    ..live()
                },
                Unpaired::NotPersons,
            ),
            (
                pp::Stands {
                    erased: true,
                    ..live()
                },
                Unpaired::Erased,
            ),
            (
                pp::Stands {
                    withdrawn: true,
                    ..live()
                },
                Unpaired::Withdrawn,
            ),
        ] {
            let prompt = Seen {
                stands: Some(stands),
                ..ok
            };
            assert_eq!(pair("employer", "Brenn Works", &prompt), Err(why));
        }
        let gone = Seen { text: None, ..ok };
        assert_eq!(
            pair("employer", "Brenn Works", &gone),
            Err(Unpaired::NoText)
        );
        let asks = seen("Who is my employer?");
        assert_eq!(
            pair("employer", "Brenn Works", &asks),
            Err(Unpaired::NotStated)
        );
    }
}
