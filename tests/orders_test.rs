use selfheal_test::orders;

#[test]
fn line_total_multiplies() {
    assert_eq!(orders::line_total(2500, 4), 10400);
    assert_eq!(orders::line_total(1999, 0), 0);
}

#[test]
fn order_total_discount_then_tax() {
    assert_eq!(orders::order_total(&[(2500, 4), (1000, 1)], 10), 11682);
}

#[test]
fn shipping_is_free_from_the_threshold() {
    assert_eq!(orders::shipping(50000), 0);
    assert_eq!(orders::shipping(49999), 4900);
}
