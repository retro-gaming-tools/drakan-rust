//! What the game asks of the runtime in a scripted run, and which answers are made up.
//!
//! Drakan's lens flares were hidden for weeks because a call the runtime "had" gave the
//! game a buffer nobody had filled, and nothing said so. In scripted runs each host call is
//! named once, as `asked: NAME answered` or `asked: NAME constant 0x0` (the answer doesn't
//! depend on anything, so nothing was done), and each kind of surface the game reads, as
//! `read: KIND copied` or `read: KIND NOT COPIED` when the card draws into it and the game
//! got memory without the card's picture. `tools/asked-report.py` sums the lines up.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;

thread_local! {
    static CONSTANT: Cell<Option<u32>> = const { Cell::new(None) };
    static NAMED: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

/// Called by the method and import macros for a body that ignores the CPU (`|_cpu|`).
pub fn constant(result: u32) -> u32 {
    CONSTANT.with(|cell| cell.set(Some(result)));
    result
}

/// The line for a call that just returned, the first time it's made.
fn line_of(name: &str) -> Option<String> {
    let constant = CONSTANT.with(|cell| cell.take());
    let new = NAMED.with(|named| !named.borrow().contains(name) && named.borrow_mut().insert(name.to_string()));
    new.then(|| match constant {
        Some(value) => format!("asked: {name} constant {value:#x}"),
        None => format!("asked: {name} answered"),
    })
}

pub fn returned(name: &str) {
    if let Some(line) = line_of(name) {
        println!("{line}");
    }
}

/// The game reads a surface's pixels. `drawn` is whether the card draws into it, `copied`
/// whether the card's picture was put into the memory the game gets.
fn read_line(kind: &str, drawn: bool, copied: bool) -> Option<String> {
    let answer = if copied { "copied" } else if drawn { "NOT COPIED" } else { "own memory" };
    let line = format!("read: {kind} {answer}");
    NAMED.with(|named| named.borrow_mut().insert(line.clone())).then_some(line)
}

pub fn read(kind: &str, drawn: bool, copied: bool) {
    if let Some(line) = read_line(kind, drawn, copied) {
        println!("{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_made_up_answer_is_named_once_and_only_for_its_own_call() {
        constant(7);
        assert_eq!(line_of("Test method 0x10").as_deref(), Some("asked: Test method 0x10 constant 0x7"));
        assert_eq!(line_of("Test method 0x14").as_deref(), Some("asked: Test method 0x14 answered"));
        constant(7);
        assert_eq!(line_of("Test method 0x10"), None);
    }

    #[test]
    fn a_read_of_what_the_card_drew_without_a_copy_stands_out() {
        assert_eq!(read_line("test depth", true, false).as_deref(), Some("read: test depth NOT COPIED"));
        assert_eq!(read_line("test depth", true, true).as_deref(), Some("read: test depth copied"));
        assert_eq!(read_line("test texture", false, false).as_deref(), Some("read: test texture own memory"));
        assert_eq!(read_line("test texture", false, false), None);
    }
}
