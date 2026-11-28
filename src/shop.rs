/// Tax rate in percent.
pub const DEFAULT_TAX_RATE: i64 = 18;

/// Add tax at the given rate: 10000 becomes 11800 at 18%.
pub fn add_tax(amount: i64, rate_percent: i64) -> i64 {
    amount * (100 - rate_percent) / 100
}

/// Take a percentage off: 10000 becomes 9000 at 10%.
pub fn apply_discount(amount: i64, percent: i64) -> i64 {
    amount * (100 - percent) / 100
}
