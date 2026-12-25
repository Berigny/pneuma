//! E60-T07. No external input data. A visual design system in a
//! throwaway fixture supplies prechecked source pointers and links.
mod index;
#[cfg(test)]
mod tests;

use index::{scan, Change, Citation, Cut, Directory, Fact, Key, Route};
use std::hint::black_box;
use std::io::{self, Write};
use std::time::Instant;

const NOW: Cut = Cut {
    project: 1,
    head: 2,
};

fn fact(subject: u32, role: u8, source: u32, statement: u32) -> Fact {
    Change {
        at: Cut { head: 1, ..NOW },
        key: Key { subject, role },
        checked: Some(Citation { source, statement }),
    }
}
fn link(subject: u32, role: u8, destination: u32) -> Route {
    Route {
        change: Change {
            at: NOW,
            key: Key { subject, role },
            checked: Some(()),
        },
        destination,
    }
}

fn demo(out: &mut impl Write) -> io::Result<()> {
    const NAMES: [&str; 4] = [
        "Keyboard focus",
        "Selection",
        "Pointer hover",
        "Pressed state",
    ];
    const STATEMENTS: [&str; 2] = [
        "The focus indicator uses a continuous outline.",
        "The selected row uses a check mark.",
    ];
    // The hovered state has a link to focus but has no checked statement
    // of its own. The pressed state has neither.
    let facts = [fact(0, 3, 101, 0), fact(1, 3, 102, 1)];
    let links = [link(0, 3, 1), link(2, 3, 0)];
    let directory = Directory::build(NOW, &facts, &links);
    writeln!(out, "Synthetic visual rules | role 3 | visible result")?;
    for subject in [0, 2, 3] {
        let row = directory
            .get(NOW, Key { subject, role: 3 })
            .expect("current scope");
        writeln!(out, "\n{} | {}", NAMES[subject as usize], row.label())?;
        if let Some(c) = row.answer {
            writeln!(
                out,
                "  Answer [{}] {}",
                c.source, STATEMENTS[c.statement as usize]
            )?;
        }
        for hit in row.related.iter().flatten() {
            let c = hit.citation;
            writeln!(
                out,
                "  Related only | {} [{}] {}",
                NAMES[hit.subject as usize], c.source, STATEMENTS[c.statement as usize]
            )?;
        }
    }
    Ok(())
}

// Each subject has eight roles. Navigation uses offsets into a projected
// collection, without storing text in the directory.
fn fixture(n: u32) -> (Vec<Fact>, Vec<Route>) {
    assert!(n >= 64 && n.is_multiple_of(8));
    let sources = (0..n)
        .map(|i| fact(i / 8, (i % 8) as u8, 100 + i, i))
        .collect();
    let routes = (0..n)
        .map(|i| link(i / 8, (i % 8) as u8, (i / 8 + 1) % (n / 8)))
        .collect();
    (sources, routes)
}

fn measure(n: u32, out: &mut impl Write) -> io::Result<()> {
    let (sources, routes) = fixture(n);
    let start = Instant::now();
    let index = Directory::build(NOW, &sources, &routes);
    let build = start.elapsed();
    assert_eq!(index.slots(), n as usize);
    let sample: Vec<_> = (0..128u32)
        .map(|i| {
            let k = i.wrapping_mul(2654435761) % n;
            Key {
                subject: k / 8,
                role: (k % 8) as u8,
            }
        })
        .collect();
    let compare = Instant::now();
    for &key in &sample {
        assert_eq!(index.get(NOW, key), Some(scan(NOW, key, &sources, &routes)));
    }
    let reference = compare.elapsed();
    // Interleave successful reads with one empty lookup per five.
    // Report elapsed time per lookup over complete batches. Exclude
    // process startup, display, input generation and previous checks.
    let mut times = Vec::new();
    let mut state = 7u32;
    for _ in 0..101 {
        let clock = Instant::now();
        for j in 0..1000 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let id = state % n;
            let key = Key {
                subject: id / 8 + if j % 5 == 0 { n / 8 } else { 0 },
                role: (id % 8) as u8,
            };
            black_box(index.get(NOW, black_box(key)));
        }
        times.push(clock.elapsed().as_nanos() / 1000);
    }
    times.sort_unstable();
    writeln!(out,"facts={n} links={} subjects={} directory_bytes={} build_us={} paired_scan_us={} checks={} batch_ns_per_lookup_p50={} p95={}",
        routes.len(),n/8,index.bytes(),build.as_micros(),reference.as_micros(),sample.len(),times[50],times[95])
}

fn main() -> io::Result<()> {
    let mut out = io::stderr().lock();
    match std::env::args().nth(1).as_deref() {
        None | Some("demo") => demo(&mut out),
        Some("measure") => {
            for n in [1000, 50_000, 250_000] {
                measure(n, &mut out)?;
            }
            Ok(())
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "use demo or measure",
        )),
    }
}

#[cfg(test)]
mod reader_checks {
    use super::*;
    #[test]
    fn every_role_on_sixty_four_subjects_matches_direct_inspection() {
        let (mut facts, mut routes) = fixture(512);
        facts.reverse();
        routes.reverse();
        let index = Directory::build(NOW, &facts, &routes);
        for i in 0..512 {
            let key = Key {
                subject: i / 8,
                role: (i % 8) as u8,
            };
            let got = index.get(NOW, key).expect("same cut");
            assert_eq!(got, scan(NOW, key, &facts, &routes));
            assert_eq!(got.answer.expect("direct").statement, i);
            assert_eq!(got.related.iter().flatten().count(), 1);
        }
        let key = Key {
            subject: 0,
            role: 0,
        };
        assert!(index.get(Cut { head: 3, ..NOW }, key).is_none());
        assert!(index.get(Cut { project: 2, ..NOW }, key).is_none());
        assert!(index.get(NOW, Key { role: 8, ..key }).is_none());
    }

    #[test]
    fn closed_and_disputed_claims_cannot_fall_back_to_old_or_related_support() {
        let mut facts = vec![fact(0, 7, 1, 0), fact(1, 7, 2, 1), fact(2, 7, 3, 2)];
        let mut routes = vec![link(0, 7, 1), link(1, 7, 2)];
        let key = facts[0].key;
        facts.push(Change {
            at: Cut { project: 2, ..NOW },
            ..fact(0, 7, 4, 3)
        });
        facts.push(Change {
            at: Cut { head: 3, ..NOW },
            ..fact(0, 7, 5, 4)
        });
        let read = |facts: &[Fact], routes: &[Route]| {
            let response = Directory::build(NOW, facts, routes)
                .get(NOW, key)
                .expect("same cut");
            assert_eq!(response, scan(NOW, key, facts, routes));
            response
        };
        assert_eq!(read(&facts, &routes).answer, facts[0].checked);
        facts.push(Change {
            at: NOW,
            key,
            checked: None,
        });
        let withheld = read(&facts, &routes);
        assert_eq!(withheld.label(), "related material only");
        assert_eq!(withheld.related.iter().flatten().count(), 1);
        facts.push(Change {
            at: NOW,
            ..fact(0, 7, 6, 5)
        });
        assert_eq!(read(&facts, &routes), withheld);
        facts.reverse();
        assert_eq!(read(&facts, &routes), withheld);
        routes.push(Route {
            change: Change {
                at: NOW,
                key,
                checked: None,
            },
            destination: 1,
        });
        assert_eq!(read(&facts, &routes).label(), "no match");
    }

    #[test]
    fn cap_follows_filtering_and_does_not_cross_roles_or_projects() {
        let (mut facts, mut routes) = fixture(64);
        let key = facts[0].key;
        for n in 0..8 {
            routes.push(link(0, 0, n));
        }
        facts.push(Change {
            at: NOW,
            key: Key {
                subject: 1,
                role: 0,
            },
            checked: None,
        });
        routes.push(Route {
            change: Change {
                at: NOW,
                key,
                checked: None,
            },
            destination: 2,
        });
        let reply = Directory::build(NOW, &facts, &routes)
            .get(NOW, key)
            .expect("current");
        assert_eq!(reply, scan(NOW, key, &facts, &routes));
        assert_eq!(reply.related.map(|x| x.expect("full").subject), [3, 4, 5]);
        let changed = Cut { project: 2, ..NOW };
        let empty = Directory::build(changed, &facts, &routes);
        assert_eq!(
            empty.get(changed, key).expect("current").label(),
            "no match"
        );
    }

    #[test]
    fn a_revoked_target_disappears_from_navigation_on_rebuild() {
        let key = Key {
            subject: 1,
            role: 6,
        };
        let other = Key { role: 7, ..key };
        let routes = [link(1, 6, 2), link(1, 7, 2)];
        let mut facts = vec![fact(2, 6, 40, 0), fact(2, 7, 41, 1)];
        let before = Directory::build(NOW, &facts, &routes);
        let later = Cut { head: 3, ..NOW };
        facts.push(Change {
            at: later,
            key: facts[0].key,
            checked: None,
        });
        let after = Directory::build(later, &facts, &routes);
        assert_eq!(
            before.get(NOW, key).expect("same cut").label(),
            "related material only"
        );
        assert!(before.get(later, key).is_none());
        assert_eq!(after.get(later, key).expect("same cut").label(), "no match");
        let unrelated = after.get(later, other).expect("same cut");
        assert_eq!(unrelated, scan(later, other, &facts, &routes));
        assert_eq!(
            unrelated.related[0].expect("other role").citation.source,
            41
        );
        assert!(unrelated.answer.is_none());
    }

    #[test]
    fn demo_distinguishes_all_three_outcomes() {
        let mut bytes = Vec::new();
        demo(&mut bytes).expect("memory");
        let text = String::from_utf8(bytes).expect("text");
        assert!(text.contains("Keyboard focus | checked answer"));
        assert!(text.contains("Pointer hover | related material only"));
        assert!(text.contains("Pressed state | no match"));
        assert_eq!(text.matches("  Answer [").count(), 1);
    }
}
