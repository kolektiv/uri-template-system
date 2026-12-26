#![warn(missing_docs)]
#![doc = include_str!("../README.md")]

mod string;
mod template;
mod value;

// =============================================================================
// URI Template
// =============================================================================

// Re-Exports

pub use self::{
    template::{
        expand::ExpandError,
        parse::ParseError,
        Template,
    },
    value::{
        Value,
        Values,
    },
};
