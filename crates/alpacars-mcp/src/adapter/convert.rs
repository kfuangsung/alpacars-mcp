//! Turning MCP inputs into alpacars values and alpacars outputs into JSON.
//!
//! Enums are converted through Alpaca's wire strings rather than by matching on SDK
//! variant names. alpacars can rename, add or reorder variants without breaking this code,
//! as long as the wire value still exists.

use alpacars::AlpacaError;
use alpacars_mcp_core::{GatewayError, GatewayResult};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;

/// Converts `from` to `T` through its wire value. Fails if the value doesn't serialize
/// back the same way, which is how an SDK enum's `Unknown` fallback shows up: a value this
/// alpacars version can't send.
pub fn wire<F: Serialize, T: Serialize + DeserializeOwned>(from: &F) -> Result<T, GatewayError> {
    let value = serde_json::to_value(from).map_err(|e| GatewayError::Other(e.to_string()))?;
    from_wire(value)
}

/// Like [`wire`], for a raw wire string such as an activity type code.
pub fn wire_str<T: Serialize + DeserializeOwned>(s: &str) -> Result<T, GatewayError> {
    from_wire(Value::String(s.to_string()))
}

fn from_wire<T: Serialize + DeserializeOwned>(value: Value) -> Result<T, GatewayError> {
    let parsed: T = serde_json::from_value(value.clone())
        .map_err(|_| GatewayError::InvalidInput(format!("unsupported value {value}")))?;
    let back = serde_json::to_value(&parsed).map_err(|e| GatewayError::Other(e.to_string()))?;
    if back != value {
        return Err(GatewayError::InvalidInput(format!(
            "unsupported value {value}"
        )));
    }
    Ok(parsed)
}

pub fn opt_wire<F: Serialize, T: Serialize + DeserializeOwned>(
    from: Option<&F>,
) -> Result<Option<T>, GatewayError> {
    from.map(wire).transpose()
}

pub fn timestamp(field: &str, s: &str) -> Result<jiff::Timestamp, GatewayError> {
    s.parse().map_err(|e| {
        GatewayError::InvalidInput(format!(
            "`{field}`: `{s}` is not an RFC 3339 time like 2026-01-02T15:04:05Z ({e})"
        ))
    })
}

pub fn opt_timestamp(
    field: &str,
    s: Option<&String>,
) -> Result<Option<jiff::Timestamp>, GatewayError> {
    s.map(|s| timestamp(field, s)).transpose()
}

pub fn date(field: &str, s: &str) -> Result<jiff::civil::Date, GatewayError> {
    s.parse().map_err(|e| {
        GatewayError::InvalidInput(format!("`{field}`: `{s}` is not a YYYY-MM-DD date ({e})"))
    })
}

pub fn opt_date(
    field: &str,
    s: Option<&String>,
) -> Result<Option<jiff::civil::Date>, GatewayError> {
    s.map(|s| date(field, s)).transpose()
}

pub fn uuid(field: &str, s: &str) -> Result<uuid::Uuid, GatewayError> {
    s.parse()
        .map_err(|_| GatewayError::InvalidInput(format!("`{field}`: `{s}` is not a UUID")))
}

/// Comma-joins a list for query parameters that take one.
pub fn csv(items: &[String]) -> String {
    items.join(",")
}

/// Serializes any alpacars response into JSON for the tool result.
pub fn json<T: Serialize>(result: Result<T, AlpacaError>) -> GatewayResult {
    let value = result.map_err(error)?;
    serde_json::to_value(value).map_err(|e| GatewayError::Other(e.to_string()))
}

/// Maps an alpacars error onto the SDK-independent [`GatewayError`].
pub fn error(e: AlpacaError) -> GatewayError {
    match e {
        // Alpaca's gateway answers 401 with an HTML page, which is noise to a model.
        AlpacaError::Api {
            status_code: 401, ..
        } => GatewayError::Auth(
            "Alpaca rejected the API key (HTTP 401). Check APCA_API_KEY_ID and \
             APCA_API_SECRET_KEY, and that paper keys are used with paper trading and live \
             keys with --live."
                .into(),
        ),
        AlpacaError::Api {
            status_code,
            code,
            message,
        } => GatewayError::Api {
            status: status_code,
            code,
            message: clean_message(message),
        },
        AlpacaError::InvalidCredentials(m) => GatewayError::Auth(m),
        AlpacaError::Http(e) => GatewayError::Transport(e.to_string()),
        #[allow(unreachable_patterns)]
        other => GatewayError::Other(other.to_string()),
    }
}

/// Reduces an HTML error page (from a proxy rather than the API) to its title.
fn clean_message(message: String) -> String {
    let lower = message.to_ascii_lowercase();
    if !lower.trim_start().starts_with('<') {
        return message;
    }
    let title = lower
        .find("<title>")
        .zip(lower.find("</title>"))
        .and_then(|(start, end)| message.get(start + "<title>".len()..end));
    match title {
        Some(t) => t.trim().to_string(),
        None => "unexpected HTML error page from Alpaca".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alpacars::trading::enums::{ActivityType, OrderSide as SdkSide};
    use alpacars_mcp_core::params::OrderSide;

    #[test]
    fn wire_converts_mcp_enums_to_sdk_enums() {
        let side: SdkSide = wire(&OrderSide::Sell).unwrap();
        assert_eq!(side, SdkSide::Sell);
    }

    #[test]
    fn wire_rejects_values_that_fall_back_to_unknown() {
        let err = wire_str::<SdkSide>("sideways").unwrap_err();
        assert!(matches!(err, GatewayError::InvalidInput(_)));
        let ok: ActivityType = wire_str("FILL").unwrap();
        assert_eq!(ok, ActivityType::Fill);
    }

    #[test]
    fn html_error_pages_are_reduced_to_their_title() {
        let html = "<html>\r\n<head><title>502 Bad Gateway</title></head><body></body></html>";
        assert_eq!(clean_message(html.into()), "502 Bad Gateway");
        assert_eq!(clean_message("insufficient qty".into()), "insufficient qty");
    }

    #[test]
    fn bad_times_are_input_errors() {
        assert!(timestamp("start", "2026-01-02T15:04:05Z").is_ok());
        assert!(matches!(
            timestamp("start", "yesterday"),
            Err(GatewayError::InvalidInput(_))
        ));
        assert!(date("d", "2026-13-01").is_err());
    }
}
