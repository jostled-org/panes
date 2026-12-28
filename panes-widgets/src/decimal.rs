use std::cmp::Ordering;

/// Compare base-ten input directly, including decimals and scientific notation.
/// Magnitude is the position of the decimal point relative to the first nonzero digit.
pub(crate) struct Decimal<'a> {
    sign: i8,
    magnitude: i64,
    significant: &'a str,
}
impl<'a> Decimal<'a> {
    pub(crate) fn parse(raw: &'a str) -> Option<Self> {
        let (sign, body) = match raw.as_bytes().first()? {
            b'-' => (-1, &raw[1..]),
            b'+' => (1, &raw[1..]),
            _ => (1, raw),
        };
        let (mantissa, exponent) = match body.split_once(['e', 'E']) {
            Some((digits, exp)) => (digits, exp.parse::<i32>().ok()?),
            None => (body, 0),
        };
        let (whole, fraction) = match mantissa.split_once('.') {
            Some(pair) => pair,
            None => (mantissa, ""),
        };
        if whole.is_empty() && fraction.is_empty() {
            return None;
        }
        if !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let significant = mantissa.trim_start_matches(['0', '.']);
        if significant.is_empty() {
            return Some(Self {
                sign: 0,
                magnitude: 0,
                significant,
            });
        }
        let leading = mantissa.len() - significant.len();
        let significant = significant.trim_end_matches(['0', '.']);
        let before = whole.len() as i64;
        let skipped = leading as i64 - i64::from(leading > whole.len());
        Some(Self {
            sign,
            magnitude: before - skipped + i64::from(exponent),
            significant,
        })
    }
    fn digits(&self) -> impl Iterator<Item = u8> + '_ {
        self.significant.bytes().filter(u8::is_ascii_digit)
    }
    pub(crate) fn compare(&self, other: &Self) -> Ordering {
        let order = self
            .magnitude
            .cmp(&other.magnitude)
            .then_with(|| self.digits().cmp(other.digits()));
        match self.sign.cmp(&other.sign) {
            Ordering::Equal if self.sign < 0 => order.reverse(),
            Ordering::Equal => order,
            sign => sign,
        }
    }
}
