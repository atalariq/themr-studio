//! Undo/redo as three plain vectors. No framework, no mutation, easy to test.
//!
//! Every edit is a snapshot. Colour palettes are tiny (a few hundred bytes), so a
//! copy-on-commit beats command objects: there is no inverse-operation bug to
//! write, and undo after an import or a preset swap behaves the same as undo
//! after a slider drag.

#[derive(Clone, Debug, PartialEq)]
pub struct History<T> {
    pub past: Vec<T>,
    pub present: T,
    pub future: Vec<T>,
}

pub const HISTORY_LIMIT: usize = 100;

pub fn create_history<T>(initial: T) -> History<T> {
    History {
        past: Vec::new(),
        present: initial,
        future: Vec::new(),
    }
}

/// Record a new state. A no-op commit is ignored.
pub fn commit<T: PartialEq>(h: History<T>, next: T) -> History<T> {
    if next == h.present {
        return h;
    }
    let mut past = h.past;
    past.push(h.present);
    if past.len() > HISTORY_LIMIT {
        let drop = past.len() - HISTORY_LIMIT;
        past.drain(..drop);
    }
    History {
        past,
        present: next,
        future: Vec::new(),
    }
}

pub fn undo<T: Clone>(h: History<T>) -> History<T> {
    let Some(prev) = h.past.last().cloned() else {
        return h;
    };
    let mut past = h.past;
    past.pop();
    let mut future = h.future;
    future.insert(0, h.present);
    History {
        past,
        present: prev,
        future,
    }
}

pub fn redo<T: Clone>(h: History<T>) -> History<T> {
    let Some(next) = h.future.first().cloned() else {
        return h;
    };
    let mut past = h.past;
    past.push(h.present);
    let mut future = h.future;
    future.remove(0);
    History {
        past,
        present: next,
        future,
    }
}

pub fn can_undo<T>(h: &History<T>) -> bool {
    !h.past.is_empty()
}

pub fn can_redo<T>(h: &History<T>) -> bool {
    !h.future.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    type S = i32;

    #[test]
    fn starts_empty() {
        let h = create_history::<S>(0);
        assert!(!can_undo(&h));
        assert!(!can_redo(&h));
    }

    #[test]
    fn walks_back_and_forward() {
        let mut h = create_history(0);
        h = commit(h, 1);
        h = commit(h, 2);
        assert_eq!(h.present, 2);
        h = undo(h);
        assert_eq!(h.present, 1);
        h = undo(h);
        assert_eq!(h.present, 0);
        assert!(!can_undo(&h));
        h = redo(h);
        assert_eq!(h.present, 1);
    }

    #[test]
    fn drops_the_future_when_a_new_edit_lands_after_undo() {
        let mut h = create_history(0);
        h = commit(h, 1);
        h = commit(h, 2);
        h = undo(h);
        h = commit(h, 9);
        assert!(h.future.is_empty());
        assert_eq!(h.present, 9);
        assert_eq!(undo(h).present, 1);
    }

    #[test]
    fn ignores_a_commit_that_changes_nothing() {
        let mut h = create_history(0);
        h = commit(h, 0);
        assert!(h.past.is_empty());
        let same = h.clone();
        assert_eq!(commit(h, 0), same);
    }

    #[test]
    fn caps_the_stack() {
        let mut h = create_history(0);
        for i in 1..=(HISTORY_LIMIT + 20) {
            h = commit(h, i as S);
        }
        assert_eq!(h.past.len(), HISTORY_LIMIT);
        assert_eq!(h.past[0], 20);
    }
}
