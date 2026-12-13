#![doc = include_str!("../README.md")]

use std::collections::BTreeMap;

use proc_macro::TokenStream;
use quote::{ToTokens, quote};

use cldr::{CurrencyData, CurrencyDisplayNames};

mod cldr;

#[proc_macro]
pub fn currencies(_input: TokenStream) -> TokenStream {
    let data = cldr::currency_data();
    let names = cldr::display_names();
    let codes: Vec<&str> = data.current_codes().into_iter().collect();
    let rows = codes.iter().map(|code| row(code, &data, &names));
    let indexes = (0..codes.len()).map(index);
    let regions = data.region_currencies().into_iter().map(|(region, code)| {
        let position = codes.binary_search(&code).expect("region currency is current");
        let index = index(position);
        quote!((#region, #index))
    });
    quote! {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct Currency(u16);

        struct CurrencyRow {
            minor_units: u8,
            cash_minor_units: u8,
            rounding: u8,
            cash_rounding: u8,
            name: &'static str,
            name_one: &'static str,
            name_other: &'static str,
            symbol: &'static str,
            narrow_symbol: Option<&'static str>,
            regions: &'static [&'static str],
        }

        impl Currency {
            pub const GENERIC_SYMBOL: &str = "\u{a4}"; // ¤

            /// All current currencies, ordered by ISO 4217 code.
            pub const ALL: &'static [Self] = &[#(Self(#indexes)),*];

            const CODES: &'static [&'static str] = &[#(#codes),*];
            const TABLE: &'static [CurrencyRow] = &[#(#rows),*];
            const REGIONS: &'static [(&'static str, u16)] = &[#(#regions),*];

            /// Returns the currency for an ISO 4217 code, or `None` if it is unknown or historic.
            pub fn new(code: &str) -> Option<Self> {
                let position = Self::CODES.binary_search(&code).ok()?;
                u16::try_from(position).ok().map(Self)
            }
            /// Returns the currency for an ISO 4217 code.
            ///
            /// # Panics
            ///
            /// Panics if `code` is unknown or historic. Use [`Self::new`] to handle that case.
            pub fn from_code(code: &str) -> Self {
                Self::new(code).unwrap_or_else(|| panic!("unknown currency code: {code}"))
            }
            /// ISO 4217 code, e.g. `"USD"`.
            pub fn code(&self) -> &'static str { Self::CODES[usize::from(self.0)] }

            /// Number of fraction digits, e.g. 2 for USD, 0 for JPY.
            pub fn minor_units(&self) -> u8 { self.row().minor_units }
            /// Fraction digits for cash payments. Falls back to [`Self::minor_units`].
            pub fn cash_minor_units(&self) -> u8 { self.row().cash_minor_units }
            /// Rounding increment in minor units. 0 means no rounding.
            pub fn rounding(&self) -> u8 { self.row().rounding }
            /// Rounding increment for cash payments, e.g. 5 for CHF. Falls back to [`Self::rounding`].
            pub fn cash_rounding(&self) -> u8 { self.row().cash_rounding }

            /// English display name, e.g. `"Euro"`.
            pub fn name(&self) -> &'static str { self.row().name }
            /// English plural form: singular if `one`, otherwise plural. Falls back to [`Self::name`].
            pub fn plural_name(&self, one: bool) -> &'static str {
                if one { self.row().name_one } else { self.row().name_other }
            }
            /// English symbol, e.g. `"€"`. Falls back to the ISO code.
            pub fn symbol(&self) -> &'static str { self.row().symbol }
            /// Narrow symbol, e.g. `"₴"`. Falls back to [`Self::GENERIC_SYMBOL`].
            pub fn narrow_symbol(&self) -> &'static str {
                self.row().narrow_symbol.unwrap_or(Self::GENERIC_SYMBOL)
            }

            /// Regions where the currency is current legal tender, as ISO 3166 codes.
            pub fn regions(&self) -> impl Iterator<Item = &'static str> { self.row().regions.iter().copied() }
            /// Primary current currency of a region, or `None` if the region is unknown.
            pub fn for_region(region: &str) -> Option<Self> {
                let position = Self::REGIONS.binary_search_by_key(&region, |&(region, _)| region).ok()?;
                Some(Self(Self::REGIONS[position].1))
            }

            fn row(&self) -> &'static CurrencyRow {
                let index = usize::from(self.0);
                &Self::TABLE[index]
            }
        }

        impl std::fmt::Debug for Currency {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.debug_tuple("Currency").field(&self.code()).finish()
            }
        }

        /// Error for a code that is not a current CLDR currency.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct UnknownCurrency;

        impl std::fmt::Display for UnknownCurrency {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("unknown currency code")
            }
        }

        impl std::error::Error for UnknownCurrency {}

        impl TryFrom<&str> for Currency {
            type Error = UnknownCurrency;

            fn try_from(code: &str) -> Result<Self, Self::Error> {
                Self::new(code).ok_or(UnknownCurrency)
            }
        }
    }.into()
}

fn index(position: usize) -> u16 {
    u16::try_from(position).expect("fewer than 65536 currencies")
}

fn row(
    code: &str,
    data: &CurrencyData,
    names: &BTreeMap<String, CurrencyDisplayNames>,
) -> impl ToTokens {
    let fraction = data.fraction(code);
    let minor_units = fraction.digits;
    let cash_minor_units = fraction.cash_digits.unwrap_or(minor_units);
    let rounding = fraction.rounding;
    let cash_rounding = fraction.cash_rounding.unwrap_or(rounding);

    let names = names
        .get(code)
        .unwrap_or_else(|| panic!("no CLDR display names for {code}"));
    let name = names.name.as_str();
    let name_one = names.name_one.as_deref().unwrap_or(name);
    let name_other = names.name_other.as_deref().unwrap_or(name);
    let symbol = names.symbol.as_deref().unwrap_or(code);
    let narrow_symbol = match names.symbol_narrow.as_deref() {
        Some(narrow) => quote!(Some(#narrow)),
        None => quote!(None),
    };

    let regions = data.regions(code);

    quote! {
        CurrencyRow {
            minor_units: #minor_units,
            cash_minor_units: #cash_minor_units,
            rounding: #rounding,
            cash_rounding: #cash_rounding,
            name: #name,
            name_one: #name_one,
            name_other: #name_other,
            symbol: #symbol,
            narrow_symbol: #narrow_symbol,
            regions: &[#(#regions),*],
        }
    }
}
