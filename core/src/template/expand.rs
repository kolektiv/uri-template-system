use std::fmt::{
    Error,
    Write,
};

use thiserror::Error;

use crate::{
    string::{
        encode::Encode,
        satisfy::{
            self,
            Satisfy,
        },
    },
    template::{
        Component,
        Expression,
        Literal,
        Modifier,
        OpLevel2,
        OpLevel3,
        Operator,
        Template,
    },
    value::{
        Value,
        Values,
    },
};

// =============================================================================
// Expand
// =============================================================================

// Traits

#[allow(clippy::module_name_repetitions)]
pub trait Expand {
    fn expand(&self, values: &Values, write: &mut impl Write) -> Result<(), ExpandError>;
}

// -----------------------------------------------------------------------------

// Errors

/// An [`Error`](std::error::Error) compatible type which may be the result of a
/// failure of [`Template::expand`] (given a valid [`Template`] and provided
/// [`Values`]).
#[allow(clippy::module_name_repetitions)]
#[derive(Debug, Error)]
pub enum ExpandError {
    /// Formatting for this expansion failed due to an internal error in
    /// [`std::fmt::Write`], which is not recoverable.
    #[error("formatting failed")]
    Format(#[from] Error),
}

// =============================================================================
// Expand - Implementations
// =============================================================================

// Template

impl Expand for Template<'_> {
    fn expand(&self, values: &Values, write: &mut impl Write) -> Result<(), ExpandError> {
        self.components
            .iter()
            .try_for_each(|component| component.expand(values, write))
    }
}

// -----------------------------------------------------------------------------

// Component

impl Expand for Component<'_> {
    fn expand(&self, values: &Values, write: &mut impl Write) -> Result<(), ExpandError> {
        match self {
            Self::Expression(expression) => expression.expand(values, write),
            Self::Literal(literal) => literal.expand(values, write),
        }
    }
}

// -----------------------------------------------------------------------------

// Expression

impl Expand for Expression<'_> {
    #[allow(clippy::cognitive_complexity)] // TODO: Reduce?
    #[allow(clippy::equatable_if_let)]
    #[allow(clippy::too_many_lines)]
    fn expand(&self, values: &Values, write: &mut impl Write) -> Result<(), ExpandError> {
        let behaviour = self
            .operator
            .as_ref()
            .map_or(&DEFAULT_BEHAVIOUR, Operator::behaviour);

        let satisfier = behaviour.allow.satisfier();
        let mut first = true;

        for (var_name, modifier) in &self.variable_list {
            // Lookup the value for the scanned variable name, and then
            //
            // * If the varname is unknown or corresponds to a variable with an
            //   undefined value (Section 2.3), then skip to the next varspec.

            let value = match values.get(var_name.name()) {
                Some(value) if value.defined() => value,
                _ => continue,
            };

            // * If this is the first defined variable for this expression,
            //   append the first string for this expression type to the result
            //   string and remember that it has been done.  Otherwise, append
            //   the sep string to the result string.

            if first {
                if let Some(c) = behaviour.first {
                    write.write_char(c)?;
                }

                first = false;
            } else {
                write.write_char(behaviour.sep)?;
            }

            if let Value::Item(value) = value {
                // If this variable's value is a string, then

                if behaviour.named {
                    // * if named is true, append the varname to the result
                    //   string using the same encoding process as for literals,
                    //   and

                    write.encode(var_name.name(), &satisfy::unreserved_or_reserved())?;

                    if value.is_empty() {
                        // + if the value is empty, append the ifemp string to
                        //   the result string and skip to the next varspec;

                        if let Some(c) = behaviour.ifemp {
                            write.write_char(c)?;
                        }
                    } else {
                        // + otherwise, append "=" to the result string.

                        write.write_char('=')?;
                    }
                }

                match modifier {
                    Some(Modifier::Prefix(length)) => {
                        // * if a prefix modifier is present and the prefix
                        //   length is less than the value string length in
                        //   number of Unicode characters, append that number of
                        //   characters from the beginning of the value string
                        //   to the result string, after pct-encoding any
                        //   characters that are not in the allow set, while
                        //   taking care not to split multi-octet or pct-encoded
                        //   triplet characters that represent a single Unicode
                        //   code point;

                        let pos = prefix_length(value, *length, &behaviour.allow);

                        write.encode(&value[..pos], &satisfier)?;
                    }
                    _ => {
                        // * otherwise, append the value to the result string
                        //   after pct-encoding any characters that are not in
                        //   the allow set.

                        write.encode(value, &satisfier)?;
                    }
                }
            } else if let Some(Modifier::Explode) = modifier {
                // else if an explode modifier is given, then

                if behaviour.named {
                    // * if named is true, then for each defined list member or
                    //   array (name, value) pair with a defined value, do:

                    if let Value::AssociativeArray(value) = value {
                        let mut first = true;

                        for (name, value) in value {
                            // + if this is not the first defined member/value,
                            //   append the sep string to the result string;

                            if first {
                                first = false;
                            } else {
                                write.write_char(behaviour.sep)?;
                            }

                            // + if this is a pair, append the name to the
                            //   result string using the same encoding process
                            //   as for literals;

                            write.encode(name, &satisfy::unreserved_or_reserved())?;

                            // + if the member/value is empty, append the ifemp
                            //   string to the result string; otherwise, append
                            //   "=" and the member/value to the result string,
                            //   after pct-encoding any member/value characters
                            //   that are not in the allow set.

                            if value.is_empty() {
                                if let Some(c) = behaviour.ifemp {
                                    write.write_char(c)?;
                                }
                            } else {
                                write.write_char('=')?;
                                write.encode(value, &satisfier)?;
                            }
                        }
                    } else if let Value::List(value) = value {
                        let mut first = true;

                        for value in value {
                            // + if this is not the first defined member/value,
                            //   append the sep string to the result string;

                            if first {
                                first = false;
                            } else {
                                write.write_char(behaviour.sep)?;
                            }

                            // + if this is a list, append the varname to the
                            //   result string using the same encoding process
                            //   as for literals;

                            write.encode(var_name.name(), &satisfy::unreserved_or_reserved())?;

                            // + if the member/value is empty, append the ifemp
                            //   string to the result string; otherwise, append
                            //   "=" and the member/value to the result string,
                            //   after pct-encoding any member/value characters
                            //   that are not in the allow set.

                            if value.is_empty() {
                                if let Some(c) = behaviour.ifemp {
                                    write.write_char(c)?;
                                }
                            } else {
                                write.write_char('=')?;
                                write.encode(value, &satisfier)?;
                            }
                        }
                    }
                } else {
                    // * else if named is false, then

                    if let Value::AssociativeArray(value) = value {
                        // + if this is an array of (name, value) pairs, append
                        //   each pair with a defined value to the result string
                        //   as "name=value", after pct-encoding any characters
                        //   that are not in the allow set, with the sep string
                        //   appended to the result between each defined pair.

                        // NOTE: An empty string is a defined value (only an
                        // absent variable or an empty list is undefined), so
                        // every member is appended.

                        let mut first = true;

                        for (name, value) in value {
                            if first {
                                first = false;
                            } else {
                                write.write_char(behaviour.sep)?;
                            }

                            write.encode(name, &satisfier)?;
                            write.write_char('=')?;
                            write.encode(value, &satisfier)?;
                        }
                    } else if let Value::List(value) = value {
                        // + if this is a list, append each defined list member
                        //   to the result string, after pct-encoding any
                        //   characters that are not in the allow set, with the
                        //   sep string appended to the result between each
                        //   defined list member.

                        let mut first = true;

                        for value in value {
                            if first {
                                first = false;
                            } else {
                                write.write_char(behaviour.sep)?;
                            }

                            write.encode(value, &satisfier)?;
                        }
                    }
                }
            } else {
                // else if no explode modifier is given, then

                if behaviour.named {
                    // * if named is true, append the varname to the result
                    //   string using the same encoding process as for literals,
                    //   and

                    write.encode(var_name.name(), &satisfy::unreserved_or_reserved())?;

                    // + if the value is empty, append the ifemp string to the
                    //   result string and skip to the next varspec;
                    // + otherwise, append "=" to the result string; and

                    // NOTE: Empty values are not meaningful currently, so this
                    // logic is skipped for now

                    write.write_char('=')?;
                }

                if let Value::AssociativeArray(value) = value {
                    // * if this variable's value is an associative array or any
                    //   other form of paired (name, value) structure, append
                    //   each pair with defined value to the result string as
                    //   "name,value", after pct-encoding any characters that
                    //   are not in the allow set, with a comma (",") appended
                    //   to the result between each defined pair.

                    let mut first = true;

                    for (name, value) in value {
                        if first {
                            first = false;
                        } else {
                            write.write_char(',')?;
                        }

                        write.encode(name, &satisfier)?;
                        write.write_char(',')?;
                        write.encode(value, &satisfier)?;
                    }
                } else if let Value::List(value) = value {
                    // * if this variable's value is a list, append each defined
                    //   list member to the result string, after pct-encoding
                    //   any characters that are not in the allow set, with a
                    //   comma (",") appended to the result between each defined
                    //   list member;

                    let mut first = true;

                    for value in value {
                        if first {
                            first = false;
                        } else {
                            write.write_char(',')?;
                        }

                        write.encode(value, &satisfier)?;
                    }
                }
            }
        }

        Ok(())
    }
}

#[derive(Debug)]
struct Behaviour {
    pub first: Option<char>,
    pub sep: char,
    pub named: bool,
    pub ifemp: Option<char>,
    pub allow: Allow,
}

#[derive(Debug)]
enum Allow {
    U,
    UR,
}

impl Allow {
    fn satisfier(&self) -> Box<dyn Satisfy> {
        match self {
            Self::U => Box::new(satisfy::unreserved()),
            Self::UR => Box::new(satisfy::unreserved_or_reserved()),
        }
    }
}

// -----------------------------------------------------------------------------

// Prefix

/// Returns the length in bytes of the first `length` characters of `value`.
///
/// Where pct-encoded triplets in a value are passed through as they are
/// (reserved and fragment expansion), the triplets which together encode one
/// code point count as one character, so that a prefix never ends within a
/// triplet or between the octets of a multi-octet character (see
/// [RFC6570 2.4.1](https://datatracker.ietf.org/doc/html/rfc6570#section-2.4.1)).
fn prefix_length(value: &str, length: usize, allow: &Allow) -> usize {
    let mut pos = 0;

    for _ in 0..length {
        let rest = &value[pos..];

        pos += match (allow, rest.chars().next()) {
            (_, None) => break,
            (Allow::UR, Some('%')) => encoded_length(rest.as_bytes()).max(1),
            (_, Some(c)) => c.len_utf8(),
        };
    }

    pos
}

/// Returns the length in bytes of the pct-encoded character at the start of
/// `bytes`: the triplets which together encode one code point, a single triplet
/// where they do not, or zero where `bytes` does not start with a triplet.
fn encoded_length(bytes: &[u8]) -> usize {
    let continuations = match triplet(bytes) {
        Some(0xc2..=0xdf) => 1,
        Some(0xe0..=0xef) => 2,
        Some(0xf0..=0xf4) => 3,
        Some(_) => 0,
        None => return 0,
    };

    let complete = (1..=continuations)
        .all(|n| matches!(bytes.get(n * 3..).and_then(triplet), Some(0x80..=0xbf)));

    if complete {
        (continuations + 1) * 3
    } else {
        3
    }
}

/// Returns the octet encoded by a pct-encoded triplet at the start of `bytes`,
/// where there is one.
fn triplet(bytes: &[u8]) -> Option<u8> {
    match bytes {
        [b'%', high, low, ..] => {
            let high = char::from(*high).to_digit(16)?;
            let low = char::from(*low).to_digit(16)?;

            u8::try_from(high << 4 | low).ok()
        }
        _ => None,
    }
}

// -----------------------------------------------------------------------------

// Operator

impl Operator {
    fn behaviour(&self) -> &Behaviour {
        match self {
            Self::Level2(op_level_2) => match op_level_2 {
                OpLevel2::Fragment => &FRAGMENT_BEHAVIOUR,
                OpLevel2::Reserved => &RESERVED_BEHAVIOUR,
            },
            Self::Level3(op_level_3) => match op_level_3 {
                OpLevel3::Label => &LABEL_BEHAVIOUR,
                OpLevel3::Path => &PATH_BEHAVIOUR,
                OpLevel3::PathParameter => &PATH_PARAMETER_BEHAVIOUR,
                OpLevel3::Query => &QUERY_BEHAVIOUR,
                OpLevel3::QueryContinuation => &QUERY_CONTINUATION_BEHAVIOUR,
            },
        }
    }
}

static DEFAULT_BEHAVIOUR: Behaviour = Behaviour {
    first: None,
    sep: ',',
    named: false,
    ifemp: None,
    allow: Allow::U,
};

static FRAGMENT_BEHAVIOUR: Behaviour = Behaviour {
    first: Some('#'),
    sep: ',',
    named: false,
    ifemp: None,
    allow: Allow::UR,
};

static RESERVED_BEHAVIOUR: Behaviour = Behaviour {
    first: None,
    sep: ',',
    named: false,
    ifemp: None,
    allow: Allow::UR,
};

static LABEL_BEHAVIOUR: Behaviour = Behaviour {
    first: Some('.'),
    sep: '.',
    named: false,
    ifemp: None,
    allow: Allow::U,
};

static PATH_BEHAVIOUR: Behaviour = Behaviour {
    first: Some('/'),
    sep: '/',
    named: false,
    ifemp: None,
    allow: Allow::U,
};

static PATH_PARAMETER_BEHAVIOUR: Behaviour = Behaviour {
    first: Some(';'),
    sep: ';',
    named: true,
    ifemp: None,
    allow: Allow::U,
};

static QUERY_BEHAVIOUR: Behaviour = Behaviour {
    first: Some('?'),
    sep: '&',
    named: true,
    ifemp: Some('='),
    allow: Allow::U,
};

static QUERY_CONTINUATION_BEHAVIOUR: Behaviour = Behaviour {
    first: Some('&'),
    sep: '&',
    named: true,
    ifemp: Some('='),
    allow: Allow::U,
};

// -----------------------------------------------------------------------------

// Literal

impl Expand for Literal<'_> {
    fn expand(&self, _values: &Values, write: &mut impl Write) -> Result<(), ExpandError> {
        write.encode(self.value, &satisfy::unreserved_or_reserved())?;

        Ok(())
    }
}

// -----------------------------------------------------------------------------

// Tests

#[cfg(test)]
mod tests {
    use crate::{
        Template,
        Value,
        Values,
    };

    fn expand(template: &str, values: &Values) -> String {
        Template::parse(template).unwrap().expand(values).unwrap()
    }

    fn composite_values() -> Values {
        Values::default()
            .add("list", Value::list(["a", "", "b"]))
            .add(
                "keys",
                Value::associative_array([("a", "1"), ("b", ""), ("c", "3")]),
            )
            .add("single", Value::list([""]))
            .add("none", Value::list(Vec::<String>::new()))
    }

    // An empty string is a defined value, so an empty member of a list or an
    // associative array is expanded like any other. Only an absent variable, an
    // explicitly undefined one or a list with no members is undefined (RFC6570
    // 2.3).

    #[test]
    fn empty_list_members_are_expanded() {
        let values = composite_values();

        assert_eq!("a,,b", expand("{list}", &values));
        assert_eq!("a,,b", expand("{+list}", &values));
        assert_eq!("/a,,b", expand("{/list}", &values));
        assert_eq!("?list=a,,b", expand("{?list}", &values));
        assert_eq!(";list=a,,b", expand("{;list}", &values));
    }

    #[test]
    fn empty_list_members_are_expanded_when_exploded() {
        let values = composite_values();

        assert_eq!("a,,b", expand("{list*}", &values));
        assert_eq!("/a//b", expand("{/list*}", &values));
        assert_eq!(".a..b", expand("{.list*}", &values));
        assert_eq!("?list=a&list=&list=b", expand("{?list*}", &values));
        assert_eq!(";list=a;list;list=b", expand("{;list*}", &values));
    }

    #[test]
    fn empty_associative_array_values_are_expanded() {
        let values = composite_values();

        assert_eq!("a,1,b,,c,3", expand("{keys}", &values));
        assert_eq!("?keys=a,1,b,,c,3", expand("{?keys}", &values));
    }

    #[test]
    fn empty_associative_array_values_are_expanded_when_exploded() {
        let values = composite_values();

        assert_eq!("a=1,b=,c=3", expand("{keys*}", &values));
        assert_eq!("/a=1/b=/c=3", expand("{/keys*}", &values));
        assert_eq!("?a=1&b=&c=3", expand("{?keys*}", &values));
        assert_eq!(";a=1;b;c=3", expand("{;keys*}", &values));
    }

    #[test]
    fn single_empty_member_is_defined_and_no_members_is_undefined() {
        let values = composite_values();

        assert_eq!("x", expand("x{single}", &values));
        assert_eq!("x/", expand("x{/single*}", &values));
        assert_eq!("x?single=", expand("x{?single}", &values));
        assert_eq!("x", expand("x{none}", &values));
        assert_eq!("x", expand("x{/none*}", &values));
        assert_eq!("x", expand("x{?none}", &values));
    }

    // A prefix is counted in characters. Where triplets are passed through
    // (reserved and fragment expansion) a pct-encoded character is one
    // character, and is never split (RFC6570 2.4.1).

    #[test]
    fn prefix_counts_characters_and_not_octets() {
        let values = Values::default().add("var", Value::item("\u{20ac}uro"));

        assert_eq!("%E2%82%AC", expand("{var:1}", &values));
        assert_eq!("%E2%82%ACu", expand("{var:2}", &values));
        assert_eq!("%E2%82%ACuro", expand("{var:9999}", &values));
    }

    #[test]
    fn prefix_does_not_split_passed_through_triplets() {
        let values = Values::default()
            .add("euro", Value::item("%E2%82%ACuro"))
            .add("a", Value::item("%41bc"))
            .add("partial", Value::item("%E2%82"))
            .add("invalid", Value::item("%zzz"));

        assert_eq!("%E2%82%AC", expand("{+euro:1}", &values));
        assert_eq!("%E2%82%ACu", expand("{+euro:2}", &values));
        assert_eq!("#%E2%82%ACu", expand("{#euro:2}", &values));
        assert_eq!("%41", expand("{+a:1}", &values));
        assert_eq!("%41b", expand("{+a:2}", &values));
        assert_eq!("%E2", expand("{+partial:1}", &values));
        assert_eq!("%E2%82", expand("{+partial:2}", &values));
        assert_eq!("%25z", expand("{+invalid:2}", &values));
    }

    #[test]
    fn prefix_treats_triplets_as_text_when_they_are_encoded() {
        let values = Values::default().add("euro", Value::item("%E2%82%ACuro"));

        assert_eq!("%25E", expand("{euro:2}", &values));
        assert_eq!("?euro=%25E2", expand("{?euro:3}", &values));
    }
}
