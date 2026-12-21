use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub(crate) struct RangeError(String);

impl Display for RangeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Nagios threshold range: `[@]start[:][end]`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct NagiosRange {
    start: f64,
    end: f64,
    inside: bool,
}

fn parse_bound(s: &str, what: &str) -> Result<f64, RangeError> {
    match s.parse::<f64>() {
        Ok(v) if !v.is_nan() => Ok(v),
        _ => Err(RangeError(format!("invalid {what} {s:?}"))),
    }
}

impl NagiosRange {
    pub(crate) fn from(s: &str) -> Result<Self, RangeError> {
        let (inside, s) = match s.strip_prefix('@') {
            Some(rest) => (true, rest),
            None => (false, s),
        };

        let (start, end) = match s.split_once(':') {
            None => (0.0, parse_bound(s, "end")?),
            Some((start, end)) => (
                match start {
                    "" => 0.0,
                    "~" => f64::NEG_INFINITY,
                    _ => parse_bound(start, "start")?,
                },
                match end {
                    "" => f64::INFINITY,
                    _ => parse_bound(end, "end")?,
                },
            ),
        };

        if start > end {
            return Err(RangeError(String::from("start is greater than end")));
        }

        Ok(Self { start, end, inside })
    }

    /// Returns true if the value should raise an alert.
    pub(crate) fn check(&self, value: f64) -> bool {
        (self.start <= value && value <= self.end) == self.inside
    }
}

impl Display for NagiosRange {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if self.inside {
            f.write_str("@")?;
        }
        if self.start == f64::NEG_INFINITY {
            f.write_str("~")?;
        } else {
            write!(f, "{}", self.start)?;
        }
        f.write_str(":")?;
        if self.end != f64::INFINITY {
            write!(f, "{}", self.end)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::NagiosRange;

    fn alert(range: &str, value: f64) -> bool {
        NagiosRange::from(range).unwrap().check(value)
    }

    #[test]
    fn ranges() {
        assert!(!alert("10", 0.0) && !alert("10", 10.0) && alert("10", 11.0) && alert("10", -1.0));
        assert!(!alert("10:", 10.0) && alert("10:", 9.0));
        assert!(!alert("~:10", -100.0) && alert("~:10", 11.0));
        assert!(!alert("10:20", 15.0) && alert("10:20", 21.0));
        assert!(alert("@10:20", 15.0) && !alert("@10:20", 9.0));
        assert!(!alert(":5", 5.0) && alert(":5", 6.0));
    }

    #[test]
    fn invalid() {
        for r in ["", "a", "1:b", "5:1", "@", "~"] {
            assert!(NagiosRange::from(r).is_err(), "{r}");
        }
    }
}
