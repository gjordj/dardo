//! A line that is put together key by key, for a system that keeps no lines
//! while nobody waits for one.

use std::mem;

#[derive(Default)]
pub struct Typed(String);

impl Typed {
    /// What the terminal has to show for a key, and the line when that ends it.
    pub fn key(&mut self, key: char) -> (String, Option<String>) {
        match key {
            '\r' | '\n' => ("\r\n".into(), Some(mem::take(&mut self.0))),
            '\x08' => {
                let gone = self.0.pop().map_or("", |_| "\x08 \x08");
                (gone.into(), None)
            }
            // Such as Esc, which is for whoever watches the keys.
            key if key.is_control() => (String::new(), None),
            key => {
                self.0.push(key);
                (key.into(), None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_make_a_line_that_ends_with_return() {
        let mut typed = Typed::default();
        let mut shown = String::new();
        let mut lines = vec![];
        for key in "\x08no\x08\x08\x1bsí\rno\r".chars() {
            let (shows, line) = typed.key(key);
            shown += &shows;
            lines.extend(line);
        }
        assert_eq!(lines, ["sí", "no"]);
        assert_eq!(shown, "no\x08 \x08\x08 \x08sí\r\nno\r\n");
    }
}
