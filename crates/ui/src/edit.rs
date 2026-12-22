//! Text editing model shared by the text fields and the text annotation tool. Positions are UTF-16 units, the same
//! DirectWrite uses for hit testing.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextEdit {
    buf: Vec<u16>,
    /// Moving end of the selection.
    pub caret: usize,
    /// Fixed end of the selection.
    pub anchor: usize,
    pub multiline: bool,
    pub max_len: usize,
    undo: Vec<(Vec<u16>, usize)>,
    redo: Vec<(Vec<u16>, usize)>,
    typing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Left,
    Right,
    WordLeft,
    WordRight,
    LineStart,
    LineEnd,
    Start,
    End,
    To(usize),
}

impl TextEdit {
    pub fn new(text: &str, multiline: bool) -> TextEdit {
        let buf: Vec<u16> = text.encode_utf16().collect();
        let n = buf.len();
        TextEdit { buf, caret: n, anchor: n, multiline, max_len: usize::MAX, ..Default::default() }
    }

    pub fn text(&self) -> String {
        String::from_utf16_lossy(&self.buf)
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    pub fn set_text(&mut self, text: &str) {
        self.buf = text.encode_utf16().collect();
        self.caret = self.buf.len();
        self.anchor = self.caret;
        self.undo.clear();
        self.redo.clear();
    }

    pub fn selection(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }

    pub fn selected_text(&self) -> String {
        let (a, b) = self.selection();
        String::from_utf16_lossy(&self.buf[a..b])
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.caret = self.buf.len();
    }

    pub fn select_word_at(&mut self, pos: usize) {
        let pos = pos.min(self.buf.len());
        let class = |i: usize| self.buf.get(i).map(|c| char_class(*c));
        let at = if pos < self.buf.len() { pos } else { pos.saturating_sub(1) };
        let Some(k) = class(at) else { return };
        let mut a = at;
        while a > 0 && class(a - 1) == Some(k) {
            a -= 1;
        }
        let mut b = at;
        while class(b) == Some(k) {
            b += 1;
        }
        self.anchor = a;
        self.caret = b;
    }

    fn snapshot(&mut self, typing: bool) {
        if !(typing && self.typing) {
            self.undo.push((self.buf.clone(), self.caret));
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
        }
        self.typing = typing;
        self.redo.clear();
    }

    fn delete_selection(&mut self) -> bool {
        let (a, b) = self.selection();
        if a == b {
            return false;
        }
        self.buf.drain(a..b);
        self.caret = a;
        self.anchor = a;
        true
    }

    /// Replaces the selection. Line breaks become spaces in single-line editors; control characters are dropped.
    pub fn insert(&mut self, s: &str) {
        let mut clean = String::with_capacity(s.len());
        for c in s.replace("\r\n", "\n").chars() {
            match c {
                '\n' | '\r' if self.multiline => clean.push('\n'),
                '\n' | '\r' | '\t' => clean.push(' '),
                c if c.is_control() => {}
                c => clean.push(c),
            }
        }
        if clean.is_empty() {
            return;
        }
        let single = clean.chars().count() == 1 && !clean.contains([' ', '\n']) && self.caret == self.anchor;
        self.snapshot(single);
        self.delete_selection();
        let mut units: Vec<u16> = clean.encode_utf16().collect();
        let room = self.max_len.saturating_sub(self.buf.len());
        if units.len() > room {
            units.truncate(room);
            if units.last().is_some_and(|u| is_high(*u)) {
                units.pop();
            }
        }
        let n = units.len();
        self.buf.splice(self.caret..self.caret, units);
        self.caret += n;
        self.anchor = self.caret;
    }

    pub fn backspace(&mut self, word: bool) {
        if self.caret == self.anchor {
            self.anchor = self.target(if word { Move::WordLeft } else { Move::Left });
        }
        if self.caret != self.anchor {
            self.snapshot(false);
            self.delete_selection();
        }
    }

    pub fn delete(&mut self, word: bool) {
        if self.caret == self.anchor {
            self.anchor = self.target(if word { Move::WordRight } else { Move::Right });
        }
        if self.caret != self.anchor {
            self.snapshot(false);
            self.delete_selection();
        }
    }

    /// Removes and returns the selected text.
    pub fn cut(&mut self) -> String {
        let s = self.selected_text();
        if !s.is_empty() {
            self.snapshot(false);
            self.delete_selection();
        }
        s
    }

    fn target(&self, m: Move) -> usize {
        let b = &self.buf;
        let n = b.len();
        match m {
            Move::Left => {
                let mut p = self.caret.saturating_sub(1);
                while p > 0 && (is_low(b[p]) || is_combining(b[p])) {
                    p -= 1;
                }
                p
            }
            Move::Right => {
                let mut p = (self.caret + 1).min(n);
                while p < n && (is_low(b[p]) || is_combining(b[p])) {
                    p += 1;
                }
                p
            }
            Move::WordLeft => {
                let mut p = self.caret;
                while p > 0 && char_class(b[p - 1]) == 0 {
                    p -= 1;
                }
                if p > 0 {
                    let k = char_class(b[p - 1]);
                    while p > 0 && char_class(b[p - 1]) == k {
                        p -= 1;
                    }
                }
                p
            }
            Move::WordRight => {
                let mut p = self.caret;
                if p < n {
                    let k = char_class(b[p]);
                    while p < n && char_class(b[p]) == k {
                        p += 1;
                    }
                }
                while p < n && char_class(b[p]) == 0 {
                    p += 1;
                }
                p
            }
            Move::LineStart => b[..self.caret].iter().rposition(|c| *c == 10).map_or(0, |i| i + 1),
            Move::LineEnd => b[self.caret..].iter().position(|c| *c == 10).map_or(n, |i| self.caret + i),
            Move::Start => 0,
            Move::End => n,
            Move::To(p) => {
                let mut p = p.min(n);
                if p > 0 && p < n && is_low(b[p]) {
                    p -= 1;
                }
                p
            }
        }
    }

    pub fn go(&mut self, m: Move, select: bool) {
        self.typing = false;
        let (a, b) = self.selection();
        self.caret = match m {
            // Without Shift, the arrows first collapse the selection to one of its ends.
            Move::Left if !select && a != b => a,
            Move::Right if !select && a != b => b,
            _ => self.target(m),
        };
        if !select {
            self.anchor = self.caret;
        }
    }

    pub fn undo(&mut self) {
        if let Some((buf, caret)) = self.undo.pop() {
            self.redo.push((std::mem::replace(&mut self.buf, buf), self.caret));
            self.caret = caret.min(self.buf.len());
            self.anchor = self.caret;
            self.typing = false;
        }
    }

    pub fn redo(&mut self) {
        if let Some((buf, caret)) = self.redo.pop() {
            self.undo.push((std::mem::replace(&mut self.buf, buf), self.caret));
            self.caret = caret.min(self.buf.len());
            self.anchor = self.caret;
            self.typing = false;
        }
    }
}

fn is_high(u: u16) -> bool {
    (0xD800..0xDC00).contains(&u)
}

fn is_low(u: u16) -> bool {
    (0xDC00..0xE000).contains(&u)
}

fn is_combining(u: u16) -> bool {
    (0x0300..=0x036F).contains(&u) || u == 0x200D || (0xFE00..=0xFE0F).contains(&u)
}

/// 0 = space, 1 = word, 2 = punctuation.
fn char_class(u: u16) -> u8 {
    match char::from_u32(u as u32) {
        Some(c) if c.is_whitespace() => 0,
        Some(c) if c.is_alphanumeric() || c == '_' => 1,
        Some(_) => 2,
        None => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_is_undone_as_one_step() {
        let mut e = TextEdit::new("", false);
        for c in ["o", "l", "á"] {
            e.insert(c);
        }
        e.insert(" ");
        e.insert("x");
        assert_eq!(e.text(), "olá x");
        e.undo();
        e.undo();
        assert_eq!(e.text(), "olá");
        e.undo();
        assert_eq!(e.text(), "");
        e.redo();
        assert_eq!(e.text(), "olá");
    }

    #[test]
    fn emoji_is_never_split() {
        let mut e = TextEdit::new("a😀b", false);
        e.go(Move::Left, false);
        e.go(Move::Left, false);
        assert_eq!(e.caret, 1);
        e.go(Move::Right, false);
        e.backspace(false);
        assert_eq!(e.text(), "ab");
    }

    #[test]
    fn word_moves_and_word_delete() {
        let mut e = TextEdit::new("abrir pasta.txt", false);
        e.go(Move::WordLeft, false);
        assert_eq!(e.caret, 12);
        e.backspace(true);
        assert_eq!(e.text(), "abrir pastatxt");
        e.go(Move::Start, false);
        e.delete(true);
        assert_eq!(e.text(), "pastatxt");
    }

    #[test]
    fn single_line_flattens_pasted_breaks_and_respects_the_limit() {
        let mut e = TextEdit::new("", false);
        e.max_len = 6;
        e.insert("a\r\nb\u{7}cdefgh");
        assert_eq!(e.text(), "a bcde");
    }

    #[test]
    fn multiline_home_and_end() {
        let mut e = TextEdit::new("um\ndois", true);
        e.go(Move::LineStart, false);
        assert_eq!(e.caret, 3);
        e.go(Move::LineEnd, true);
        assert_eq!(e.selected_text(), "dois");
        e.insert("três\n");
        assert_eq!(e.text(), "um\ntrês\n");
    }

    #[test]
    fn select_word() {
        let mut e = TextEdit::new("um dois três", false);
        e.select_word_at(4);
        assert_eq!(e.selected_text(), "dois");
        e.select_word_at(99);
        assert_eq!(e.selected_text(), "três");
    }
}
