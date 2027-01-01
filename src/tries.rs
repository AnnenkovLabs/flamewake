//! Notices that the work no longer moves, so that the head thinks once before it goes on.

use crate::{settle::Seen, tape::Call};
use serde_json::Value;

/// What the hands did in one turn, and the agent's window after it.
pub struct Try { pub steps: String, pub after: Seen }

impl Try {
    /// The steps of a turn, nothing when it only looked.
    pub fn steps(calls: &[Call]) -> Option<String> {
        let steps: String = calls.iter().filter(|c| c.name == "hand")
            .filter_map(|c| serde_json::from_str::<Value>(&c.args).ok()).map(|a| a["steps"].to_string()).collect();
        (!steps.is_empty()).then_some(steps)
    }
    fn again(&self, before: &Self) -> bool { self.steps == before.steps && !self.after.moved(&before.after) }
}

#[derive(Default)]
pub struct Tries {
    last: Vec<Try>,
    /// The windows it has already thought about in this task.
    places: Vec<Seen>,
}

impl Tries {
    pub fn add(&mut self, one: Try) {
        self.last.push(one);
        if self.last.len() > 4 { self.last.remove(0); }
    }
    /// The same call three times, two calls in turn, or any four calls, and the window stays what it was.
    // shortcut: a change as small as a blinking caret is no change, compare smaller cells once drawing pixel by pixel matters
    pub fn stuck(&self) -> bool {
        match &self.last[..] {
            [.., a, b, c] if b.again(a) && c.again(a) => true,
            [a, b, c, d] => c.again(a) && d.again(b) || [b, c, d].iter().all(|t| !t.after.moved(&a.after)),
            _ => false,
        }
    }
    /// Starts anew after a thought. False when two thoughts about this very window have not helped.
    pub fn think(&mut self) -> bool {
        let Some(Try { after, .. }) = self.last.pop() else { return true };
        self.last.clear();
        let fresh = self.places.iter().filter(|p| !after.moved(p)).count() < 2;
        self.places.push(after);
        fresh
    }
}

#[test]
fn work_that_stands_still_is_noticed() {
    // Each try is what was done and what the window looked like after it.
    let run = |tries: &[(&str, u8)]| {
        let mut all = Tries::default();
        for &(key, look) in tries {
            let call = Call { call: 0, name: "hand", args: format!(r#"{{"doing":"{look}","steps":[{{"down":"{key}"}}]}}"#), result: String::new(), state: "" };
            all.add(Try { steps: Try::steps(&[call]).unwrap(), after: Seen::plain(look) });
        }
        all
    };
    for (tries, stuck) in [
        (&[("a", 0), ("a", 0)][..], false),
        (&[("a", 0), ("a", 0), ("a", 0)], true),
        // Page after page, or a file after another from the same list.
        (&[("a", 0), ("a", 50), ("a", 100), ("a", 150)], false),
        (&[("a", 50), ("back", 0), ("b", 100), ("back", 0)], false),
        (&[("a", 0), ("b", 50), ("a", 0), ("b", 50)], true),
        (&[("a", 0), ("b", 0), ("c", 0)], false),
        (&[("a", 0), ("b", 0), ("c", 0), ("d", 0)], true),
        // It moved in between.
        (&[("a", 0), ("a", 50), ("a", 0), ("a", 0)], false),
    ] {
        assert_eq!(run(tries).stuck(), stuck, "{tries:?}");
    }
    let mut all = run(&[]);
    for (look, fresh) in [(0, true), (0, true), (100, true), (0, false)] {
        for _ in 0..3 { all.add(run(&[("a", look)]).last.pop().unwrap()) }
        assert!(all.stuck());
        assert_eq!(all.think(), fresh);
        assert!(!all.stuck());
    }
    assert!(Try::steps(&[]).is_none());
}
