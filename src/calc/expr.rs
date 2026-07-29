use super::error::Error;
use super::token::Token;
use super::value::Value;

#[derive(Debug)]
pub struct Expression {
    tokens: Vec<Token>,
}

impl Expression {
    pub fn new(raw: &str) -> Result<Self, Error> {
        let tokens = Self::tokenize(raw)?;
        Self::validate_tokens(&tokens)?;
        Ok(Self { tokens })
    }

    fn tokenize(raw: &str) -> Result<Vec<Token>, Error> {
        let raw = raw.trim().replace(' ', "");

        let mut tokens: Vec<Token> = Vec::new();
        let mut num = String::new();

        for char in raw.chars() {
            if char.is_ascii_digit() || char == '.' {
                num.push(char);
                continue;
            }

            if !num.is_empty() {
                let n = num.parse::<f64>()?;
                tokens.push(Token::Num(n));
                num.clear();
            }

            match Token::from_char(char) {
                Some(t) => tokens.push(t),
                None => return Err(Error::UnknownChar(char)),
            }
        }

        // flush last number if string ends with a number
        if !num.is_empty() {
            let n = num.parse::<f64>()?;
            tokens.push(Token::Num(n));
        }

        Ok(tokens)
    }

    fn validate_tokens(tokens: &[Token]) -> Result<(), Error> {
        const MIN_TOKENS: usize = 3;

        if tokens.len() < MIN_TOKENS {
            return Err(Error::TooShort {
                min: MIN_TOKENS,
                got: tokens.len(),
            });
        }

        if tokens[0].is_operator() {
            return Err(Error::LeadingOperator);
        }

        let mut parens: Vec<usize> = Vec::new();

        for (i, tok) in tokens.iter().enumerate() {
            // calculate parens
            match tok {
                Token::LParen => parens.push(i),
                Token::RParen if parens.pop().is_none() => {
                    return Err(Error::UnmatchedCloseParen(i));
                }
                _ => {}
            }

            // validate ordering
            let next_tok = tokens.get(i + 1);

            match (tok, next_tok) {
                (tok, Some(next_tok)) if tok.is_operator() && next_tok.is_operator() => {
                    return Err(Error::ConsecutiveOperators(i));
                }
                (Token::Num(_), Some(Token::Num(_))) => {
                    return Err(Error::ConsecutiveNumbers(i));
                }
                (tok, None) if tok.is_operator() => {
                    return Err(Error::TrailingOperator);
                }
                _ => {}
            }
        }

        if let Some(i) = parens.first() {
            return Err(Error::UnclosedParen(*i));
        }

        Ok(())
    }

    fn rpn_output(&self) -> Vec<Token> {
        let mut output: Vec<Token> = Vec::new();
        let mut ops: Vec<Token> = Vec::new();

        for tok in &self.tokens {
            match tok {
                Token::Num(_) => output.push(*tok),
                Token::LParen => ops.push(*tok),
                Token::RParen => {
                    while let Some(op) = ops.pop() {
                        if op == Token::LParen {
                            break;
                        }
                        output.push(op);
                    }
                }
                _ => {
                    while let Some(last) = ops.last() {
                        if *last == Token::LParen {
                            break;
                        }
                        if last.precedence() < tok.precedence() {
                            break;
                        }
                        if last.precedence() == tok.precedence() && !tok.is_left_associative() {
                            break;
                        }
                        output.push(ops.pop().unwrap());
                    }
                    ops.push(*tok);
                }
            }
        }

        while let Some(op) = ops.pop() {
            output.push(op);
        }

        output
    }

    // evaluates expression using Shunting-Yard Algorithm
    // https://en.wikipedia.org/wiki/Shunting_yard_algorithm
    pub fn eval(&self) -> Result<Value, Error> {
        let output = self.rpn_output();
        let mut nums: Vec<f64> = Vec::new();

        for tok in &output {
            if let Token::Num(n) = tok {
                nums.push(*n);
                continue;
            }

            let b = nums.pop().ok_or(Error::Internal)?;
            let a = nums.pop().ok_or(Error::Internal)?;
            let res = match tok {
                Token::Plus => a + b,
                Token::Minus => a - b,
                Token::Mul => a * b,
                Token::Div if b == 0.0 => return Err(Error::DivisionByZero),
                Token::Div => a / b,
                Token::Pow => a.powf(b),
                _ => return Err(Error::Internal),
            };

            nums.push(res);
        }

        nums.pop().map(Value::new).ok_or(Error::Internal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f64 = 1e-9;

    fn eval(input: &str) -> f64 {
        Expression::new(input)
            .and_then(|expr| expr.eval())
            .map(Value::as_f64)
            .unwrap_or_else(|e| panic!("expected `{input}` to evaluate, got error: {e}"))
    }

    fn err(input: &str) -> Error {
        match Expression::new(input).and_then(|expr| expr.eval()) {
            Ok(res) => panic!("expected `{input}` to fail, but it evaluated to {res}"),
            Err(e) => e,
        }
    }

    #[test]
    fn evaluates_valid_expressions() {
        // (input, expected result)
        let cases: &[(&str, f64)] = &[
            // single operators
            ("1+2", 3.0),
            ("10-3", 7.0),
            ("4*5", 20.0),
            ("20/4", 5.0),
            ("2^3", 8.0),
            // precedence
            ("3+5*5", 28.0),
            ("2+3*4+5", 19.0),
            ("10-2*3", 4.0),
            ("2*3^2", 18.0), // pow binds tighter than mul: 2*(3^2)
            // parentheses, including nesting
            ("(3+5)*5", 40.0),
            ("(2+3)*(4+5)", 45.0),
            ("((2+3))*2", 10.0),
            ("((1+1)*(2+2))^2", 64.0), // (2*4)^2 = 8^2
            // exponent right-associativity
            ("2^2^3", 256.0), // 2^(2^3) = 2^8
            ("2^3^2", 512.0), // 2^(3^2) = 2^9
            // decimals + a non-terminating result exercising the epsilon compare
            ("1.5+2.5", 4.0),
            ("1/3*3", 1.0),
            // whitespace is stripped
            (" 3 + 5 * 5 ", 28.0),
            // longer mixed expression: 3*9 - 4/2 = 27 - 2
            ("(1+2)*3^2-4/2", 25.0),
        ];

        for &(input, want) in cases {
            let got = eval(input);
            assert!(
                (got - want).abs() < EPSILON,
                "eval(`{input}`) = {got}, want {want}",
            );
        }
    }

    #[test]
    fn rejects_invalid_expressions() {
        type Matcher = fn(&Error) -> bool;
        let cases: &[(&str, Matcher)] = &[
            // too few tokens (length checked before ordering rules)
            ("1", |e| matches!(e, Error::TooShort { .. })),
            ("1+", |e| matches!(e, Error::TooShort { .. })),
            // leading / trailing operators
            ("+1+2", |e| matches!(e, Error::LeadingOperator)),
            ("1+2+", |e| matches!(e, Error::TrailingOperator)),
            // consecutive operators
            ("1++2", |e| matches!(e, Error::ConsecutiveOperators(_))),
            // paren mismatches
            ("(1+2", |e| matches!(e, Error::UnclosedParen(_))),
            ("1+2)", |e| matches!(e, Error::UnmatchedCloseParen(_))),
            // lexing errors
            ("1+a", |e| matches!(e, Error::UnknownChar('a'))),
            ("1.2.3+1", |e| matches!(e, Error::ParseNumber(_))),
            // eval-time error
            ("1/0", |e| matches!(e, Error::DivisionByZero)),
        ];

        for &(input, is_expected) in cases {
            let got = err(input);
            assert!(
                is_expected(&got),
                "err(`{input}`) returned unexpected variant: {got:?}",
            );
        }
    }
}
