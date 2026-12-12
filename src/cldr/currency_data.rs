use serde::{Deserialize, Deserializer};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn currency_data() -> CurrencyData {
    let json = include_str!("../../data/currencyData.json");
    let root: Root = serde_json::from_str(json).expect("valid CLDR currencyData.json");
    root.supplemental.currency_data
}

#[derive(Deserialize)]
struct Root {
    supplemental: Supplemental,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Supplemental {
    currency_data: CurrencyData,
}

#[derive(Deserialize)]
pub(crate) struct CurrencyData {
    fractions: BTreeMap<String, FractionInfo>,
    region: BTreeMap<String, Vec<RegionCurrency>>,
}

impl CurrencyData {
    pub(crate) fn current_codes(&self) -> BTreeSet<&str> {
        self.current().map(|(_, code)| code).collect()
    }

    pub(crate) fn regions(&self, code: &str) -> Vec<&str> {
        self.current()
            .filter(|&(_, current)| current == code)
            .map(|(region, _)| region)
            .collect()
    }

    pub(crate) fn region_currencies(&self) -> BTreeMap<&str, &str> {
        let mut primary = BTreeMap::new();
        for (region, code) in self.current() {
            primary.entry(region).or_insert(code);
        }
        primary
    }

    pub(crate) fn fraction(&self, code: &str) -> &FractionInfo {
        self.fractions.get(code).unwrap_or(&self.fractions["DEFAULT"])
    }

    fn current(&self) -> impl Iterator<Item = (&str, &str)> {
        self.region.iter().flat_map(|(region, currencies)| {
            currencies
                .iter()
                .flatten()
                .filter(|(_, info)| info.is_current())
                .map(move |(code, _)| (region.as_str(), code.as_str()))
        })
    }
}

#[derive(Deserialize)]
pub(crate) struct FractionInfo {
    #[serde(rename = "_rounding", deserialize_with = "num")]
    pub(crate) rounding: u8,
    #[serde(rename = "_digits", deserialize_with = "num")]
    pub(crate) digits: u8,
    #[serde(rename = "_cashRounding", deserialize_with = "opt_num", default)]
    pub(crate) cash_rounding: Option<u8>,
    #[serde(rename = "_cashDigits", deserialize_with = "opt_num", default)]
    pub(crate) cash_digits: Option<u8>,
}

type RegionCurrency = BTreeMap<String, CurrencyInfo>;

#[derive(Deserialize)]
struct CurrencyInfo {
    #[serde(rename = "_to")]
    to: Option<String>,
    #[serde(rename = "_tender")]
    tender: Option<String>,
}

impl CurrencyInfo {
    fn is_current(&self) -> bool {
        let ended = self.to.is_some();
        let legal_tender = self.tender.as_deref() != Some("false");
        !ended && legal_tender
    }
}

fn num<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u8, D::Error> {
    String::deserialize(deserializer)?
        .parse()
        .map_err(serde::de::Error::custom)
}
fn opt_num<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u8>, D::Error> {
    num(deserializer).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(json: &str) -> CurrencyInfo {
        serde_json::from_str(json).unwrap()
    }

    fn fixture() -> CurrencyData {
        serde_json::from_str(
            r#"{
                "fractions": {
                    "DEFAULT": {"_rounding": "0", "_digits": "2"},
                    "IDR": {"_rounding": "0", "_digits": "0"}
                },
                "region": {
                    "BO": [{"BOB": {"_from": "1987-01-01"}}, {"BOV": {"_tender": "false"}}],
                    "BT": [{"BTN": {"_from": "1974-04-16"}}, {"INR": {"_from": "1907-01-01"}}],
                    "DE": [{"EUR": {"_from": "1999-01-01"}}, {"DEM": {"_from": "1948-06-20", "_to": "2002-02-28"}}],
                    "FR": [{"EUR": {"_from": "1999-01-01"}}],
                    "ID": [{"IDR": {"_from": "1965-12-13"}}]
                }
            }"#,
        )
        .unwrap()
    }

    #[test]
    fn open_ended_tender_is_current() {
        let info = info(r#"{"_from": "1999-01-01"}"#);

        let current = info.is_current();

        assert!(current);
    }

    #[test]
    fn ended_currency_is_not_current() {
        let info = info(r#"{"_from": "1948-06-20", "_to": "2002-02-28"}"#);

        let current = info.is_current();

        assert!(!current);
    }

    #[test]
    fn non_tender_is_not_current() {
        let info = info(r#"{"_tender": "false"}"#);

        let current = info.is_current();

        assert!(!current);
    }

    #[test]
    fn fraction_parses_string_numbers() {
        let json = r#"{"_rounding": "0", "_digits": "2", "_cashRounding": "5"}"#;

        let fraction: FractionInfo = serde_json::from_str(json).unwrap();

        assert_eq!(fraction.rounding, 0);
        assert_eq!(fraction.digits, 2);
        assert_eq!(fraction.cash_rounding, Some(5));
        assert_eq!(fraction.cash_digits, None);
    }

    #[test]
    fn current_codes_include_current_currencies() {
        let data = fixture();

        let codes = data.current_codes();

        assert!(codes.contains("EUR"));
        assert!(codes.contains("IDR"));
    }

    #[test]
    fn current_codes_skip_historic_currencies() {
        let data = fixture();

        let codes = data.current_codes();

        assert!(!codes.contains("DEM"));
    }

    #[test]
    fn current_codes_skip_non_tender_currencies() {
        let data = fixture();

        let codes = data.current_codes();

        assert!(!codes.contains("BOV"));
    }

    #[test]
    fn fraction_uses_currency_entry() {
        let data = fixture();

        let fraction = data.fraction("IDR");

        assert_eq!(fraction.digits, 0);
    }

    #[test]
    fn fraction_falls_back_to_default() {
        let data = fixture();

        let fraction = data.fraction("USD");

        assert_eq!(fraction.digits, 2);
    }

    #[test]
    fn regions_list_current_users() {
        let data = fixture();

        let regions = data.regions("EUR");

        assert_eq!(regions, ["DE", "FR"]);
    }

    #[test]
    fn historic_currency_has_no_regions() {
        let data = fixture();

        let regions = data.regions("DEM");

        assert!(regions.is_empty());
    }

    #[test]
    fn region_currency_is_first_current_entry() {
        let data = fixture();

        let currencies = data.region_currencies();

        assert_eq!(currencies.get("BT"), Some(&"BTN"));
        assert_eq!(currencies.get("DE"), Some(&"EUR"));
    }
}
