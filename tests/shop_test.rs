use selfheal_test::shop;

#[test]
fn add_tax_default_rate() {
    assert_eq!(shop::add_tax(10000, shop::DEFAULT_TAX_RATE), 11800);
}

#[test]
fn add_tax_given_rate() {
    assert_eq!(shop::add_tax(10000, 5), 10500);
}

#[test]
fn apply_discount_takes_the_percentage_off() {
    assert_eq!(shop::apply_discount(10000, 10), 9000);
    assert_eq!(shop::apply_discount(10000, 0), 10000);
}
