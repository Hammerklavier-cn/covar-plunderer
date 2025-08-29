use thiserror::Error;

use crate::parser::Token;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Regex pattern '{pattern}' failed to match '{target}'")]
    RegexFailedError { pattern: String, target: String },

    #[error("Expected {expected:?} but found {found:?}")]
    SyntaxError { expected: Vec<Token>, found: Token },

    #[error("Syntax EOF: expected {expected:?}")]
    SyntaxEofError { expected: Vec<Token> },

    #[error("{existing} is provided already, but {new} is newly found")]
    DuplicateError { existing: String, new: String },

    #[error("Not implemented")]
    NotImplementedError,
}
