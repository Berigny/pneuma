//! Test only. Each level starts a fresh frame. No step enters a record code.
use super::*;
use pneuma_lattice::{Position, Step};
use pneuma_walks::{check_steps, Verdict};

fn frame(c: Category, change: bool) -> Vec<Step> {
    let mut out = Vec::new();
    for rest in (0..if change { 8 } else { 4 }).step_by(2) {
        out.extend(
            [
                Position::node(rest),
                Position::CONSTRAINT,
                Position::ADAPTATION,
                Position::node(rest + 1),
            ]
            .into_iter()
            .map(|p| c.step(p)),
        );
    }
    out
}

fn walk(c: Category, change: bool) -> Vec<Step> {
    let mut trace = frame(Category::CORE, false);
    for level in c.lineage() {
        trace.extend(frame(level, change && level == c));
    }
    trace
}

pub(super) fn placed(name: &str, open: &Open) -> Option<Path> {
    let path = check(name, open, true, true)?;
    let c = Place::parse(name)?.category();
    (check_steps(&walk(c, false), open, true, true) == Verdict::Lawful).then_some(path)
}

#[test]
fn canonical_frames_repeat_under_each_kind_but_do_not_license_a_hop() {
    let open = wide();
    for block in 1..=26 {
        let root = Category::block(block).expect("block");
        let child = root.kind(1).expect("slot");
        let leaf = child.kind(2).expect("slot");
        for c in [root, child, leaf] {
            for change in [false, true] {
                let trace = walk(c, change);
                assert_eq!(trace.len(), 8 * (1 + c.depth() + usize::from(change)));
                assert_eq!(check_steps(&trace, &open, true, true), Verdict::Lawful);
                for (o, x) in [(true, false), (false, true), (false, false)] {
                    assert!(check_steps(&trace, &open, o, x).is_refused());
                }
                for i in 0..trace.len() {
                    if trace[i].position.is_centre() {
                        let mut reversed = trace.clone();
                        reversed.swap(i, i + 1);
                        assert!(check_steps(&reversed, &open, true, true).is_refused());
                    }
                }
            }
        }
        let mut down = walk(leaf, false);
        down.extend(frame(child, false));
        assert!(check_steps(&down, &open, true, true).is_refused());
        let mut back = walk(leaf, true);
        back.extend(frame(child, false));
        assert_eq!(check_steps(&back, &open, true, true), Verdict::Lawful);
        back.extend(frame(root, false));
        assert!(check_steps(&back, &open, true, true).is_refused());
    }
    let mut shortcut = walk(Category::block(1).expect("text"), true);
    shortcut.extend(frame(Category::block(2).expect("images"), false));
    assert!(check_steps(&shortcut, &open, true, true).is_refused());
    assert!(placed("b15", &Open::none()).is_none());
}
