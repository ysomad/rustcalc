use std::num::ParseFloatError;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("unknown character '{0}'")]
    UnknownChar(char),

    #[error("invalid number")]
    ParseNumber(#[from] ParseFloatError),

    #[error("expression must have at least {min} tokens, got {got}")]
    TooShort { min: usize, got: usize },

    #[error("expression cannot start with an operator")]
    LeadingOperator,

    #[error("expression cannot end with an operator")]
    TrailingOperator,

    #[error("two operators in a row at position {0}")]
    ConsecutiveOperators(usize),

    #[error("two numbers in a row at position {0}")]
    ConsecutiveNumbers(usize),

    #[error("unexpected closing paren at position {0}")]
    UnmatchedCloseParen(usize),

    #[error("unclosed paren at position {0}")]
    UnclosedParen(usize),

    #[error("division by zero")]
    DivisionByZero,

    #[error("internal error: malformed expression")]
    Internal,
}
