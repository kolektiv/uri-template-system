// =============================================================================
// Satisfy
// =============================================================================

// Traits

pub trait Satisfy {
    fn satisfy(&self, input: &str) -> usize;
}

impl Satisfy for Box<dyn Satisfy> {
    fn satisfy(&self, input: &str) -> usize {
        self.as_ref().satisfy(input)
    }
}

// -----------------------------------------------------------------------------

// Common

pub fn unreserved() -> impl Satisfy {
    Ascii::new(is_unreserved_ascii)
}

pub fn unreserved_or_reserved() -> impl Satisfy {
    (
        Ascii::new(|b| is_unreserved_ascii(b) || is_reserved_ascii(b)),
        PercentEncoded,
    )
}

#[rustfmt::skip]
#[allow(clippy::match_like_matches_macro)]
#[inline]
const fn is_unreserved_ascii(b: u8) -> bool {
    match b {
        | b'\x61'..=b'\x7a' // a..z
        | b'\x41'..=b'\x5a' // A..Z
        | b'\x30'..=b'\x39' // 0..9
        | b'\x2d'..=b'\x2e' // -, .
        | b'\x5f'           // _
        | b'\x7e' => true,  // ~
        _ => false,
    }
}

#[rustfmt::skip]
#[allow(clippy::match_like_matches_macro)]
#[inline]
const fn is_reserved_ascii(b: u8) -> bool {
    match b {
        _ if is_general_delimiter_ascii(b) => true,
        _ if is_sub_delimiter_ascii(b) => true,
        _ => false,
    }
}

#[rustfmt::skip]
#[allow(clippy::match_like_matches_macro)]
#[inline]
const fn is_general_delimiter_ascii(b: u8) -> bool {
    match b {
        | b'\x23'           // #
        | b'\x2f'           // /
        | b'\x3a'           // :
        | b'\x3f'           // ?
        | b'\x40'           // @
        | b'\x5b'           // [
        | b'\x5d' => true,  // ]
        _ => false,
    }
}

#[rustfmt::skip]
#[allow(clippy::match_like_matches_macro)]
#[inline]
const fn is_sub_delimiter_ascii(b: u8) -> bool {
    match b {
        | b'\x21'           // !
        | b'\x24'           // $
        | b'\x26'..=b'\x2c' // &, ', (, ), *, +, ,
        | b'\x3b'           // ;
        | b'\x3d' => true,  // =
        _ => false,
    }
}

// =============================================================================
// Satisfy - Implementations
// =============================================================================

// ASCII

pub struct Ascii<P>
where
    P: Fn(u8) -> bool,
{
    predicate: P,
}

impl<P> Ascii<P>
where
    P: Fn(u8) -> bool + 'static,
{
    pub const fn new(predicate: P) -> Self {
        Self { predicate }
    }
}

impl<P> Satisfy for Ascii<P>
where
    P: Fn(u8) -> bool,
{
    fn satisfy(&self, input: &str) -> usize {
        input
            .bytes()
            .position(|b| !b.is_ascii() || !(self.predicate)(b))
            .unwrap_or(input.len())
    }
}

// -----------------------------------------------------------------------------

// Percent-Encoded

pub struct PercentEncoded;

impl Satisfy for PercentEncoded {
    fn satisfy(&self, input: &str) -> usize {
        let mut pos = 0;

        loop {
            match &input.as_bytes()[pos..] {
                [b'%', a, b, ..] if a.is_ascii_hexdigit() && b.is_ascii_hexdigit() => pos += 3,
                _ => break,
            }
        }

        pos
    }
}

// ----------------------------------------------------------------------------

// Unicode

pub struct Unicode<P>
where
    P: Fn(char) -> bool,
{
    predicate: P,
}

impl<P> Unicode<P>
where
    P: Fn(char) -> bool + 'static,
{
    pub const fn new(predicate: P) -> Self {
        Self { predicate }
    }
}

impl<P> Satisfy for Unicode<P>
where
    P: Fn(char) -> bool,
{
    fn satisfy(&self, input: &str) -> usize {
        input
            .char_indices()
            .find(|(_, c)| c.is_ascii() || !(self.predicate)(*c))
            .map_or(input.len(), |(position, _)| position)
    }
}

// -----------------------------------------------------------------------------

// Composite - Tuple 2

impl<S1, S2> Satisfy for (S1, S2)
where
    S1: Satisfy,
    S2: Satisfy,
{
    fn satisfy(&self, input: &str) -> usize {
        let mut pos = 0;
        let mut exhausted = (true, true);

        loop {
            if input[pos..].is_empty() {
                break;
            }

            if exhausted.0 {
                match self.0.satisfy(&input[pos..]) {
                    n if n > 0 => {
                        pos += n;
                        exhausted.1 = true;
                    }
                    _ => {}
                }

                exhausted.0 = false;
            }

            if exhausted.1 {
                match self.1.satisfy(&input[pos..]) {
                    n if n > 0 => {
                        pos += n;
                        exhausted.0 = true;
                    }
                    _ => {}
                }

                exhausted.1 = false;
            }

            if !(exhausted.0 || exhausted.1) {
                break;
            }
        }

        pos
    }
}

// -----------------------------------------------------------------------------

// Composite - Tuple 3

impl<S1, S2, S3> Satisfy for (S1, S2, S3)
where
    S1: Satisfy,
    S2: Satisfy,
    S3: Satisfy,
{
    fn satisfy(&self, input: &str) -> usize {
        let mut pos = 0;
        let mut exhausted = (true, true, true);

        loop {
            if input[pos..].is_empty() {
                break;
            }

            if exhausted.0 {
                match self.0.satisfy(&input[pos..]) {
                    n if n > 0 => {
                        pos += n;
                        exhausted.1 = true;
                        exhausted.2 = true;
                    }
                    _ => {}
                }

                exhausted.0 = false;
            }

            if exhausted.1 {
                match self.1.satisfy(&input[pos..]) {
                    n if n > 0 => {
                        pos += n;
                        exhausted.0 = true;
                        exhausted.2 = true;
                    }
                    _ => {}
                }

                exhausted.1 = false;
            }

            if exhausted.2 {
                match self.2.satisfy(&input[pos..]) {
                    n if n > 0 => {
                        pos += n;
                        exhausted.0 = true;
                        exhausted.1 = true;
                    }
                    _ => {}
                }

                exhausted.2 = false;
            }

            if !(exhausted.0 || exhausted.1 || exhausted.2) {
                break;
            }
        }

        pos
    }
}

// -----------------------------------------------------------------------------

// Tests

#[cfg(test)]
mod tests {
    use super::*;

    const fn is_a(b: u8) -> bool {
        b == b'a'
    }

    const fn is_e_acute(c: char) -> bool {
        c == '\u{e9}'
    }

    // A composite satisfier matches the longest prefix made of any sequence of
    // its parts, whichever part matches first and whichever follows it.

    #[test]
    fn tuple_2_matches_parts_in_any_order() {
        let satisfier = (Ascii::new(is_a), PercentEncoded);

        for (input, expected) in [
            ("", 0),
            ("b", 0),
            ("a", 1),
            ("%41", 3),
            ("a%41", 4),
            ("%41a", 4),
            ("a%41a%41", 8),
            ("%41a%41a", 8),
            ("%41ab", 4),
            ("%4", 0),
        ] {
            assert_eq!(expected, satisfier.satisfy(input), "{input}");
        }
    }

    #[test]
    fn tuple_3_matches_parts_in_any_order() {
        let satisfier = (Ascii::new(is_a), PercentEncoded, Unicode::new(is_e_acute));

        for (input, expected) in [
            ("", 0),
            ("b", 0),
            ("a", 1),
            ("%41", 3),
            ("\u{e9}", 2),
            ("a%41", 4),
            ("%41a", 4),
            ("a\u{e9}", 3),
            ("\u{e9}a", 3),
            ("%41\u{e9}", 5),
            ("\u{e9}%41", 5),
            ("a%41\u{e9}", 6),
            ("a\u{e9}%41", 6),
            ("%41a\u{e9}", 6),
            ("%41\u{e9}a", 6),
            ("\u{e9}a%41", 6),
            ("\u{e9}%41a", 6),
            ("%41a%41a\u{e9}\u{e9}a%41", 16),
            ("%41ab", 4),
            ("\u{e9}\u{e9}b", 4),
        ] {
            assert_eq!(expected, satisfier.satisfy(input), "{input}");
        }
    }
}
