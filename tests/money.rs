//! Amounts are shown as quetzales: "Q 1,234.50".

use app::money::quetzales;

#[test]
fn amounts_have_the_sign_thousands_and_two_decimals() {
    assert_eq!(quetzales("35"), "Q 35.00");
    assert_eq!(quetzales("35.5"), "Q 35.50");
    assert_eq!(quetzales("1234.50"), "Q 1,234.50");
    assert_eq!(quetzales("1234567.00"), "Q 1,234,567.00");
    assert_eq!(quetzales("0"), "Q 0.00");
    assert_eq!(quetzales("-5.25"), "-Q 5.25");
}
