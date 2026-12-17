//! Amounts as quetzales, "Q 1,234.50" (the JS twin is `resources/js/format.js`).

/// Formats a decimal text such as `1234.5`. Amounts come from `DECIMAL(10,2)` columns, so more than two
/// decimals are cut, not rounded.
pub fn quetzales(amount: &str) -> String {
    let (sign, unsigned) = amount.strip_prefix('-').map_or(("", amount), |rest| ("-", rest));
    let (whole, cents) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    let whole = if whole.is_empty() { "0" } else { whole };

    let mut grouped = String::new();
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }

    format!("{sign}Q {grouped}.{cents:0<2.2}")
}
