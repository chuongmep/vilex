//! The key that carries the text Vilex types on macOS.
//!
//! macOS sends text to an app as the press of some key. On macOS 27 a press is lost if the typist still holds that
//! same key, while the backspaces before it arrive. Vilex used the key a: và became v whenever f came before a was up.

/// Key codes of letters that are seldom held while a mark is typed: z, b, k, then the old a
const CARRIERS: [u16; 4] = [6, 11, 40, 0];

/// A key that is up, to carry text
pub fn carrier(is_held: impl Fn(u16) -> bool) -> u16 {
    let free = CARRIERS.into_iter().find(|key| !is_held(*key));
    free.unwrap_or(CARRIERS[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_never_comes_with_a_held_key() {
        assert_ne!(carrier(|key| key == 0), 0);
        for held in CARRIERS {
            assert_ne!(carrier(|key| key == held), held);
        }
        for up in CARRIERS {
            assert_eq!(carrier(|key| key != up), up);
        }
        assert_eq!(carrier(|_| true), CARRIERS[0]);
    }
}
