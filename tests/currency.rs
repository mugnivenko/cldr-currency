currency_cldr::currencies!();

fn currency(code: &str) -> Currency {
    Currency::new(code).unwrap()
}

#[test]
fn new_accepts_current_code() {
    let code = "USD";

    let currency = Currency::new(code);

    assert!(currency.is_some());
}

#[test]
fn new_rejects_historic_code() {
    let code = "DEM";

    let currency = Currency::new(code);

    assert!(currency.is_none());
}

#[test]
fn new_rejects_unknown_code() {
    let code = "XYZ";

    let currency = Currency::new(code);

    assert!(currency.is_none());
}

#[test]
fn from_code_returns_currency() {
    let code = "IDR";

    let currency = Currency::from_code(code);

    assert_eq!(currency.code(), "IDR");
}

#[test]
#[should_panic(expected = "unknown currency code: XYZ")]
fn from_code_panics_on_unknown_code() {
    let code = "XYZ";

    Currency::from_code(code);
}

#[test]
fn try_from_accepts_current_code() {
    let code = "EUR";

    let currency = Currency::try_from(code);

    assert_eq!(currency, Ok(self::currency("EUR")));
}

#[test]
fn try_from_rejects_unknown_code() {
    let code = "XYZ";

    let currency = Currency::try_from(code);

    assert_eq!(currency, Err(UnknownCurrency));
}

#[test]
fn all_lists_current_currencies() {
    let all = Currency::ALL;

    let codes: Vec<&str> = all.iter().map(Currency::code).collect();

    assert!(codes.contains(&"EUR"));
    assert!(!codes.contains(&"DEM"));
}

#[test]
fn code_round_trips() {
    let euro = currency("EUR");

    let code = euro.code();

    assert_eq!(code, "EUR");
}

#[test]
fn minor_units_use_cldr_fraction() {
    let yen = currency("JPY");

    let minor_units = yen.minor_units();

    assert_eq!(minor_units, 0);
}

#[test]
fn minor_units_default_to_two() {
    let dollar = currency("USD");

    let minor_units = dollar.minor_units();

    assert_eq!(minor_units, 2);
}

#[test]
fn cash_minor_units_use_cash_digits() {
    let koruna = currency("CZK");

    let cash_minor_units = koruna.cash_minor_units();

    assert_eq!(cash_minor_units, 0);
}

#[test]
fn cash_minor_units_fall_back_to_minor_units() {
    let dollar = currency("USD");

    let cash_minor_units = dollar.cash_minor_units();

    assert_eq!(cash_minor_units, 2);
}

#[test]
fn cash_rounding_uses_cash_rounding() {
    let franc = currency("CHF");

    let cash_rounding = franc.cash_rounding();

    assert_eq!(cash_rounding, 5);
}

#[test]
fn cash_rounding_falls_back_to_rounding() {
    let dollar = currency("USD");

    let cash_rounding = dollar.cash_rounding();

    assert_eq!(cash_rounding, dollar.rounding());
}

#[test]
fn name_is_display_name() {
    let euro = currency("EUR");

    let name = euro.name();

    assert_eq!(name, "Euro");
}

#[test]
fn plural_name_picks_count_form() {
    let euro = currency("EUR");

    let (one, other) = (euro.plural_name(true), euro.plural_name(false));

    assert_eq!(one, "euro");
    assert_eq!(other, "euros");
}

#[test]
fn symbol_is_cldr_symbol() {
    let euro = currency("EUR");

    let symbol = euro.symbol();

    assert_eq!(symbol, "€");
}

#[test]
fn narrow_symbol_is_cldr_narrow_symbol() {
    let hryvnia = currency("UAH");

    let narrow_symbol = hryvnia.narrow_symbol();

    assert_eq!(narrow_symbol, "₴");
}

#[test]
fn narrow_symbol_falls_back_to_generic_symbol() {
    let dinar = currency("BHD");

    let narrow_symbol = dinar.narrow_symbol();

    assert_eq!(narrow_symbol, Currency::GENERIC_SYMBOL);
}

#[test]
fn regions_list_current_users() {
    let euro = currency("EUR");

    let regions: Vec<&str> = euro.regions().collect();

    assert!(regions.contains(&"DE"));
}

#[test]
fn for_region_finds_primary_currency() {
    let region = "JP";

    let currency = Currency::for_region(region);

    assert_eq!(currency, Some(self::currency("JPY")));
}

#[test]
fn for_region_rejects_unknown_region() {
    let region = "QQ";

    let currency = Currency::for_region(region);

    assert!(currency.is_none());
}
