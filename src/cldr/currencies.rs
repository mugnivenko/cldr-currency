use serde::Deserialize;
use std::collections::BTreeMap;

pub(crate) fn display_names() -> BTreeMap<String, CurrencyDisplayNames> {
    let json = include_str!("../../data/currencies.json");
    let root: Root = serde_json::from_str(json).expect("valid CLDR currencies.json");
    let locale = root.main.into_values().next().expect("one locale in currencies.json");
    locale.numbers.currencies
}

#[derive(Deserialize)]
struct Root {
    main: BTreeMap<String, Locale>, // "en"
}

#[derive(Deserialize)]
struct Locale {
    numbers: Numbers,
}

#[derive(Deserialize)]
struct Numbers {
    currencies: BTreeMap<String, CurrencyDisplayNames>,
}

#[derive(Deserialize)]
pub(crate) struct CurrencyDisplayNames {
    #[serde(rename = "displayName")]
    pub(crate) name: String,
    #[serde(rename = "displayName-count-one")]
    pub(crate) name_one: Option<String>,
    #[serde(rename = "displayName-count-other")]
    pub(crate) name_other: Option<String>,
    pub(crate) symbol: Option<String>,
    #[serde(rename = "symbol-alt-narrow")]
    pub(crate) symbol_narrow: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_parse_cldr_keys() {
        let json = r#"{
            "displayName": "Indonesian Rupiah",
            "displayName-count-one": "Indonesian rupiah",
            "symbol": "IDR",
            "symbol-alt-narrow": "Rp"
        }"#;

        let names: CurrencyDisplayNames = serde_json::from_str(json).unwrap();

        assert_eq!(names.name, "Indonesian Rupiah");
        assert_eq!(names.name_one.as_deref(), Some("Indonesian rupiah"));
        assert_eq!(names.name_other, None);
        assert_eq!(names.symbol.as_deref(), Some("IDR"));
        assert_eq!(names.symbol_narrow.as_deref(), Some("Rp"));
    }

    #[test]
    fn root_reaches_locale_currencies() {
        let json = r#"{
            "main": {"en": {"numbers": {"currencies": {
                "EUR": {"displayName": "Euro", "symbol": "€"}
            }}}}
        }"#;

        let root: Root = serde_json::from_str(json).unwrap();

        let euro = &root.main["en"].numbers.currencies["EUR"];
        assert_eq!(euro.name, "Euro");
        assert_eq!(euro.symbol.as_deref(), Some("€"));
    }

    #[test]
    fn missing_symbols_are_none() {
        let json = r#"{"displayName": "German Mark"}"#;

        let names: CurrencyDisplayNames = serde_json::from_str(json).unwrap();

        assert_eq!(names.symbol, None);
        assert_eq!(names.symbol_narrow, None);
    }
}
