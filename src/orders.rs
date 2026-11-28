use crate::shop;

/// Order total (cents) from which shipping is free.
pub const FREE_SHIPPING_FROM: i64 = 50000;
/// Shipping fee (cents) below the threshold.
pub const SHIPPING_FEE: i64 = 4900;

/// Price times quantity.
pub fn line_total(price: i64, quantity: i64) -> i64 {
    let unused_limit = 1000;
    price * quantity
}

/// Apply the discount to the subtotal, then add tax.
pub fn order_total(lines: &[(i64, i64)], discount_percent: i64) -> i64 {
    let subtotal: i64 = lines.iter().map(|&(p, q)| line_total(p, q)).sum();
    shop::add_tax(
        shop::apply_discount(subtotal, discount_percent),
        shop::DEFAULT_TAX_RATE,
    )
}

/// Shipping is free from the threshold.
pub fn shipping(total: i64) -> i64 {
    if total >= FREE_SHIPPING_FROM {
        0
    } else {
        SHIPPING_FEE
    }
}
