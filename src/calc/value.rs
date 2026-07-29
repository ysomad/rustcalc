use std::fmt;

/// Numeric result of evaluating an [`super::Expression`].
///
/// Its `Display` impl renders like a typical calculator: plain for everyday
/// magnitudes, scientific (~8 significant digits, trailing zeros trimmed) for
/// very large / very small values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Value(f64);

impl Value {
    pub fn new(raw: f64) -> Self {
        Self(raw)
    }

    #[cfg(test)]
    pub fn as_f64(self) -> f64 {
        self.0
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = self.0;
        if !value.is_finite() {
            return write!(f, "{value}"); // inf / -inf / NaN
        }
        let abs = value.abs();
        if value == 0.0 || (1e-4..1e15).contains(&abs) {
            return write!(f, "{value}");
        }
        let s = format!("{value:.7e}"); // 8 sig digits, e.g. "1.4446245e44" / "1.0000000e-5"
        let (mantissa, exp) = s.split_once('e').expect("{:e} always emits 'e'");
        let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
        let sign = if exp.starts_with('-') { "" } else { "+" };
        write!(f, "{mantissa}e{sign}{exp}")
    }
}

#[cfg(test)]
mod tests {
    use super::Value;

    fn show(raw: f64) -> String {
        Value::new(raw).to_string()
    }

    #[test]
    fn plain_for_everyday_magnitudes() {
        assert_eq!(show(128.0), "128");
        assert_eq!(show(0.0), "0");
        assert_eq!(show(1.0 / 3.0), "0.3333333333333333");
        assert_eq!(show(-42.5), "-42.5");
    }

    #[test]
    fn scientific_for_large_and_small() {
        assert_eq!(show(1.4446245272825497e44), "1.4446245e+44");
        assert_eq!(show(1e-5), "1e-5");
        assert_eq!(show(1.23e21), "1.23e+21");
        assert_eq!(show(-1.8e20), "-1.8e+20");
    }

    #[test]
    fn threshold_boundaries() {
        assert_eq!(show(9.99e14), "999000000000000"); // just below 1e15: plain
        assert_eq!(show(1e15), "1e+15"); // at 1e15: scientific
    }

    #[test]
    fn non_finite_passes_through() {
        assert_eq!(show(f64::INFINITY), "inf");
        assert_eq!(show(f64::NEG_INFINITY), "-inf");
        assert_eq!(show(f64::NAN), "NaN");
    }
}
