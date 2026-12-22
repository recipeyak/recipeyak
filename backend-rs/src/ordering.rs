//! Port of the parts of `recipeyak.ordering` the API uses: fractional
//! positions, strings of printable ASCII that sort in order.
//!
//! Ordering code taken from Figma's app bundle.
//!
//! <https://www.figma.com/blog/realtime-editing-of-ordered-sequences/#fractional-indexing/>
//! <https://web.archive.org/web/20200326040431/https://www.figma.com/figbuild/symlinks/figma_app.0380b72e2bc066b109c64b66ba865baa.min.js>
//! <https://steve.dignam.xyz/2020/03/31/practical-ordering/>

const START_CHAR_CODE: u8 = 32;
const END_CHAR_CODE: u8 = 126;

/// `FIRST_POSITION`
pub const FIRST_POSITION: &str = "!";

/// `position_after`: a position that sorts after `pos`. Characters outside
/// printable ASCII are left as they are, like Django, which only asserts on
/// them in development.
pub fn position_after(pos: &str) -> String {
    let chars: Vec<char> = pos.chars().collect();
    for i in (0..chars.len()).rev() {
        let code = chars[i] as u32;
        if code < u32::from(END_CHAR_CODE) {
            let mut position: String = chars[..i].iter().collect();
            // Only out of range for a code below START_CHAR_CODE, which
            // Django would also produce.
            position.push(char::from_u32(code + 1).unwrap_or(char::REPLACEMENT_CHARACTER));
            return position;
        }
    }
    let mut position = pos.to_owned();
    position.push(char::from(START_CHAR_CODE + 1));
    position
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_position() {
        assert_eq!(FIRST_POSITION, char::from(START_CHAR_CODE + 1).to_string());
    }

    #[test]
    fn position_after_increments_the_last_character_it_can() {
        assert_eq!(position_after("!"), "\"");
        assert_eq!(position_after("a"), "b");
        assert_eq!(position_after("ab"), "ac");
        assert_eq!(position_after("a~"), "b");
        assert_eq!(position_after("~"), "~!");
        assert_eq!(position_after("~~"), "~~!");
        assert_eq!(position_after("17.76"), "17.77");
        for pos in ["!", "a", "a~", "~", "17.76", "zz"] {
            assert!(position_after(pos).as_str() > pos, "{pos}");
        }
    }
}
