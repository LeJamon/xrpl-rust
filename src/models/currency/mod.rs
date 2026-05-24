pub mod issued_currency;
pub mod xrp;

use crate::models::Model;
use alloc::borrow::Cow;
pub use issued_currency::*;
use serde::{Deserialize, Deserializer, Serialize};
use strum_macros::Display;
pub use xrp::*;

use super::{IssuedCurrencyAmount, XRPAmount};

pub trait ToAmount<'a, A> {
    fn to_amount(&self, value: Cow<'a, str>) -> A;
}

#[derive(Debug, PartialEq, Eq, Clone, Serialize, Display)]
#[serde(untagged)]
pub enum Currency<'a> {
    /// IssuedCurrency variant must be checked first (requires both currency and issuer fields)
    IssuedCurrency(IssuedCurrency<'a>),
    /// XRP variant (only requires currency field set to "XRP")
    XRP(XRP<'a>),
}

impl<'de, 'a> Deserialize<'de> for Currency<'a> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;

        // Check if it's an object (both IssuedCurrency and XRP are objects)
        if let Some(obj) = value.as_object() {
            let has_currency = obj.contains_key("currency");
            let has_issuer = obj.contains_key("issuer");

            // Try to deserialize as IssuedCurrency if issuer field exists (more specific variant)
            if has_issuer {
                if let Ok(ic) = serde_json::from_value::<IssuedCurrency>(value.clone()) {
                    return Ok(Currency::IssuedCurrency(ic));
                }
            }

            // Try to deserialize as XRP if currency field exists and equals "XRP"
            if has_currency {
                if let Ok(xrp) = serde_json::from_value::<XRP>(value.clone()) {
                    // Validate that XRP currency is actually "XRP"
                    if xrp.currency == "XRP" {
                        return Ok(Currency::XRP(xrp));
                    }
                }
            }

            // If we got here with an object but it doesn't match either variant, error
            return Err(serde::de::Error::custom(
                "Invalid Currency object: must have 'issuer' for IssuedCurrency or 'currency'='XRP' for XRP"
            ));
        }

        Err(serde::de::Error::custom("Currency must be a JSON object"))
    }
}

impl<'a> Model for Currency<'a> {
    fn get_errors(&self) -> crate::models::XRPLModelResult<()> {
        match self {
            Currency::IssuedCurrency(issued_currency) => issued_currency.get_errors(),
            Currency::XRP(xrp) => xrp.get_errors(),
        }
    }
}

impl<'a> Default for Currency<'a> {
    fn default() -> Self {
        Self::XRP(XRP::new())
    }
}

impl<'a> From<IssuedCurrency<'a>> for Currency<'a> {
    fn from(value: IssuedCurrency<'a>) -> Self {
        Self::IssuedCurrency(value)
    }
}

impl<'a> From<XRP<'a>> for Currency<'a> {
    fn from(value: XRP<'a>) -> Self {
        Self::XRP(value)
    }
}

impl<'a> From<IssuedCurrencyAmount<'a>> for Currency<'a> {
    fn from(value: IssuedCurrencyAmount<'a>) -> Self {
        IssuedCurrency::new(value.currency, value.issuer).into()
    }
}

impl<'a> From<XRPAmount<'a>> for Currency<'a> {
    fn from(_value: XRPAmount<'a>) -> Self {
        XRP::new().into()
    }
}

impl<'a> From<&IssuedCurrencyAmount<'a>> for Currency<'a> {
    fn from(value: &IssuedCurrencyAmount<'a>) -> Self {
        IssuedCurrency::new(value.currency.clone(), value.issuer.clone()).into()
    }
}

impl<'a> From<&XRPAmount<'a>> for Currency<'a> {
    fn from(_value: &XRPAmount<'a>) -> Self {
        XRP::new().into()
    }
}
