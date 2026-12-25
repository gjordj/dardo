//! The keyboard of an X server: which key types a symbol, and which keys type
//! nothing at all.

const SHIFT: u32 = 0xffe1;

/// A key by its number, and the one of Shift when it has to be down with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stroke {
    pub key: u8,
    pub shift: Option<u8>,
}

/// As the server tells of it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Keyboard {
    /// The number of the first key.
    pub first: u8,
    /// So many symbols has each key. The first two are those of the first
    /// layout, alone and with Shift. What AltGr types comes after those of the
    /// second one.
    pub width: usize,
    pub symbols: Vec<u32>,
}

impl Keyboard {
    fn keys(&self) -> impl Iterator<Item = (u8, &[u32])> {
        (self.first..=u8::MAX).zip(self.symbols.chunks(self.width.max(1)))
    }

    /// How the first layout types it: every key that does so alone, then those
    /// that do with Shift. A symbol behind AltGr is not among them.
    pub fn strokes(&self, symbol: u32) -> Vec<Stroke> {
        let with = |column: usize, shift| {
            let keys = self.keys().filter(move |(_, types)| types.get(column) == Some(&symbol));
            keys.map(move |(key, _)| Stroke { key, shift })
        };
        let shift = self.keys().find(|(_, types)| types.first() == Some(&SHIFT));
        let shifted = shift.into_iter().flat_map(|(shift, _)| with(1, Some(shift)));
        with(0, None).chain(shifted).collect()
    }

    fn is_free(&self, key: u8) -> bool {
        self.keys()
            .any(|(number, types)| number == key && types.iter().all(|symbol| *symbol == 0))
    }

    /// From now on the key types this, whatever else is down.
    pub fn set(&mut self, key: u8, symbol: u32) {
        let at = usize::from(key.saturating_sub(self.first)) * self.width;
        if let Some(types) = self.symbols.get_mut(at..at + self.width) {
            types.fill(symbol);
        }
    }
}

/// The keys that type nothing on any of these keyboards.
pub fn free_on_all(keyboards: &[Keyboard]) -> Vec<u8> {
    let first = keyboards.first().into_iter().flat_map(Keyboard::keys);
    let free = first.filter(|(key, _)| keyboards.iter().all(|keyboard| keyboard.is_free(*key)));
    free.map(|(key, _)| key).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTER: u32 = 0xff0d;

    /// Five keys from number 8 on, of a Spanish keyboard.
    fn keyboard() -> Keyboard {
        #[rustfmt::skip]
        let symbols = vec![
            // Alone, with Shift, both of the second layout, with AltGr.
            0x32, 0x22, 0x32, 0x22, 0x40,
            SHIFT, 0, SHIFT, 0, 0,
            0, 0, 0, 0, 0,
            ENTER, 0, ENTER, 0, 0,
            0, 0, 0, 0, 0,
        ];
        Keyboard {
            first: 8,
            width: 5,
            symbols,
        }
    }

    #[test]
    fn a_symbol_is_typed_alone_or_with_shift_and_not_from_behind_another_key() {
        let one = |key, shift| vec![Stroke { key, shift }];
        assert_eq!(keyboard().strokes('2' as u32), one(8, None));
        assert_eq!(keyboard().strokes('"' as u32), one(8, Some(9)));
        assert_eq!(keyboard().strokes(ENTER), one(11, None));
        assert!(keyboard().strokes('@' as u32).is_empty());
        // Without a Shift nothing is typed with it.
        let mut without = keyboard();
        without.set(9, 0);
        assert!(without.strokes('"' as u32).is_empty());
    }

    #[test]
    fn a_key_that_types_nothing_can_type_something() {
        let mut keyboard = keyboard();
        assert_eq!(free_on_all(&[keyboard.clone()]), [10, 12]);
        keyboard.set(12, '@' as u32);
        assert_eq!(keyboard.strokes('@' as u32)[0], Stroke { key: 12, shift: None });
        assert_eq!(free_on_all(&[keyboard]), [10]);
    }

    #[test]
    fn a_key_of_another_keyboard_is_not_free() {
        let mut other = keyboard();
        other.set(10, 0xff22);
        assert_eq!(free_on_all(&[keyboard(), other]), [12]);
        // One with fewer keys says nothing of the others.
        let small = Keyboard {
            symbols: vec![0; 15],
            ..keyboard()
        };
        assert_eq!(free_on_all(&[keyboard(), small]), [10]);
        assert!(free_on_all(&[]).is_empty());
    }
}
