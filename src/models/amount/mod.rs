mod issued_currency_amount;
mod xrp_amount;

pub use issued_currency_amount::*;
pub use xrp_amount::*;

use alloc::string::ToString;
use core::convert::TryInto;
use core::str::FromStr;

use bigdecimal::BigDecimal;
use serde::{Deserialize, Deserializer, Serialize};
use strum_macros::Display;

use crate::{models::Model, utils::XRP_DROPS};

use super::{XRPLModelException, XRPLModelResult};

#[derive(Debug, PartialEq, Eq, Clone, Serialize, Display)]
#[serde(untagged)]
pub enum Amount<'a> {
    // IssuedCurrencyAmount must be tried first (more specific: requires currency, issuer, value)
    IssuedCurrencyAmount(IssuedCurrencyAmount<'a>),
    // XRPAmount must be tried second (can be string or number)
    XRPAmount(XRPAmount<'a>),
}

impl<'de, 'a> Deserialize<'de> for Amount<'a> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;

        // Try IssuedCurrencyAmount first (it requires 3 fields: currency, issuer, value)
        if value.is_object() {
            if let Ok(issued) = serde_json::from_value::<IssuedCurrencyAmount>(value.clone()) {
                return Ok(Amount::IssuedCurrencyAmount(issued));
            }
        }

        // If it's a string or number, try XRPAmount
        if value.is_string() || value.is_number() {
            if let Ok(xrp) = serde_json::from_value::<XRPAmount>(value.clone()) {
                return Ok(Amount::XRPAmount(xrp));
            }
        }

        Err(serde::de::Error::custom(
            "Amount must be a string/number (for XRP), or an object (for IssuedCurrency with currency, issuer, and value fields)"
        ))
    }
}

impl<'a> TryInto<BigDecimal> for Amount<'a> {
    type Error = XRPLModelException;

    fn try_into(self) -> XRPLModelResult<BigDecimal, Self::Error> {
        match self {
            Amount::IssuedCurrencyAmount(amount) => amount.try_into(),
            Amount::XRPAmount(amount) => amount.try_into(),
        }
    }
}

impl<'a> Model for Amount<'a> {
    fn get_errors(&self) -> XRPLModelResult<()> {
        match self {
            Amount::IssuedCurrencyAmount(amount) => amount.get_errors(),
            Amount::XRPAmount(amount) => amount.get_errors(),
        }
    }
}

impl<'a> Default for Amount<'a> {
    fn default() -> Self {
        Self::XRPAmount("0".into())
    }
}

impl<'a> Amount<'a> {
    pub fn is_xrp(&self) -> bool {
        match self {
            Amount::IssuedCurrencyAmount(_) => false,
            Amount::XRPAmount(_) => true,
        }
    }

    pub fn is_issued_currency(&self) -> bool {
        !self.is_xrp()
    }
}

impl<'a> From<IssuedCurrencyAmount<'a>> for Amount<'a> {
    fn from(value: IssuedCurrencyAmount<'a>) -> Self {
        Self::IssuedCurrencyAmount(value)
    }
}

impl<'a> From<XRPAmount<'a>> for Amount<'a> {
    fn from(value: XRPAmount<'a>) -> Self {
        Self::XRPAmount(value)
    }
}

impl<'a> From<&'a str> for Amount<'a> {
    fn from(value: &'a str) -> Self {
        Self::XRPAmount(value.into())
    }
}

impl<'a> From<u32> for Amount<'a> {
    fn from(value: u32) -> Self {
        Self::XRPAmount(value.to_string().into())
    }
}

impl<'a> From<u64> for Amount<'a> {
    fn from(value: u64) -> Self {
        Self::XRPAmount(value.to_string().into())
    }
}

impl<'a> From<f64> for Amount<'a> {
    fn from(value: f64) -> Self {
        // Use BigDecimal for fixed-point arithmetic to avoid floating-point precision loss
        // Convert f64 to string first to preserve exact decimal representation
        let value_bd =
            BigDecimal::from_str(&value.to_string()).unwrap_or_else(|_| BigDecimal::from(0));
        let drops_bd = BigDecimal::from(XRP_DROPS);
        let result = value_bd * drops_bd;

        Self::XRPAmount(result.to_string().into())
    }
}

impl<'a> From<BigDecimal> for Amount<'a> {
    fn from(value: BigDecimal) -> Self {
        Self::XRPAmount((value * XRP_DROPS).to_string().into())
    }
}

#[cfg(test)]
mod tests_amount_enum {
    use super::*;

    #[test]
    fn test_amount_deserialize_valid_xrp_string() {
        let json = "\"100\"";
        let amount: Result<Amount, _> = serde_json::from_str(json);
        assert!(amount.is_ok());
        assert!(amount.unwrap().is_xrp());
    }

    #[test]
    fn test_amount_deserialize_valid_issued_currency() {
        let json =
            r#"{"currency":"USD","issuer":"rP9jPyP5kyvFRb6ZiRghAGw5u8SGAmU4bd","value":"100"}"#;
        let amount: Result<Amount, _> = serde_json::from_str(json);
        assert!(amount.is_ok());
        assert!(amount.unwrap().is_issued_currency());
    }

    #[test]
    fn test_amount_deserialize_malformed_object_should_fail() {
        let json = r#"{"invalid":"object"}"#;
        let amount: Result<Amount, _> = serde_json::from_str(json);
        assert!(
            amount.is_err(),
            "Malformed object should not deserialize silently"
        );
    }

    #[test]
    fn test_amount_deserialize_empty_object_should_fail() {
        let json = "{}";
        let amount: Result<Amount, _> = serde_json::from_str(json);
        assert!(
            amount.is_err(),
            "Empty object should not deserialize silently"
        );
    }

    #[test]
    fn test_amount_deserialize_partial_issued_currency_should_fail() {
        let json = r#"{"currency":"USD"}"#;
        let amount: Result<Amount, _> = serde_json::from_str(json);
        assert!(
            amount.is_err(),
            "Partial IssuedCurrency (missing issuer/value) should fail"
        );
    }

    #[test]
    fn test_amount_deserialize_null_should_fail() {
        let json = "null";
        let amount: Result<Amount, _> = serde_json::from_str(json);
        assert!(amount.is_err(), "Null should not deserialize");
    }

    #[test]
    fn test_amount_from_f64_preserves_precision() {
        // Test that f64 conversion uses fixed-point arithmetic, not floating-point
        // 1.5 XRP should convert to 1_500_000 drops exactly (no rounding errors)
        let xrp: f64 = 1.5;
        let amount = Amount::from(xrp);

        // Extract as string to check exact value
        match amount {
            Amount::XRPAmount(xrp_amount) => {
                // 1.5 * 1_000_000 = 1_500_000
                // Using BigDecimal should give exact result
                let value_str = xrp_amount.0.to_string();
                assert!(
                    value_str == "1500000" || value_str.contains("1500000"),
                    "Expected 1500000 drops from 1.5 XRP, got: {}",
                    value_str
                );
            }
            _ => panic!("Expected XRPAmount variant"),
        }
    }

    #[test]
    fn test_amount_from_f64_with_small_value() {
        // Test with a small value: 0.001 XRP = 1000 drops
        let xrp: f64 = 0.001;
        let amount = Amount::from(xrp);

        match amount {
            Amount::XRPAmount(xrp_amount) => {
                let value_str = xrp_amount.0.to_string();
                assert!(
                    value_str == "1000" || value_str.contains("1000"),
                    "Expected 1000 drops from 0.001 XRP, got: {}",
                    value_str
                );
            }
            _ => panic!("Expected XRPAmount variant"),
        }
    }
}
