use crate::error::AppError;
use crate::gemini::models::{validate_free_tier_model, RawGeminiLookupPayload, WordLookupResult};
use crate::gemini::prompts::build_lookup_request_body;
use reqwest::{Client, StatusCode};
use serde::Deserialize;
use std::time::Duration;
use url::Url;

const GEMINI_API_HOST: &str = "generativelanguage.googleapis.com";
const GEMINI_REQUEST_TIMEOUT: Duration = Duration::from_secs(25);
const MAX_WORD_LENGTH: usize = 80;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GeminiApiResponse {
    #[serde(default)]
    candidates: Vec<GeminiCandidate>,
    #[serde(default)]
    prompt_feedback: Option<GeminiPromptFeedback>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GeminiPromptFeedback {
    #[serde(default)]
    block_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GeminiCandidate {
    #[serde(default)]
    content: Option<GeminiContent>,
    #[serde(default)]
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GeminiContent {
    #[serde(default)]
    parts: Vec<GeminiPart>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GeminiPart {
    #[serde(default)]
    text: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GeminiErrorEnvelope {
    #[serde(default)]
    error: Option<GeminiErrorDetail>,
}

#[derive(Debug, Deserialize)]
struct GeminiErrorDetail {
    #[serde(default)]
    message: Option<String>,
}

/// Validates that an outbound URL targets the official Gemini HTTPS endpoint cleanly.
pub fn validate_gemini_url(raw_url: &str) -> Result<Url, AppError> {
    let parsed = Url::parse(raw_url)
        .map_err(|_| AppError::Validation("Invalid Gemini API endpoint URL.".to_string()))?;

    if parsed.scheme() != "https" {
        return Err(AppError::Validation(
            "Gemini API endpoint must use HTTPS.".to_string(),
        ));
    }
    if parsed.host_str() != Some(GEMINI_API_HOST) {
        return Err(AppError::Validation(
            "Gemini API endpoint host validation failed.".to_string(),
        ));
    }
    if parsed.port().is_some() || !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(AppError::Validation(
            "Gemini API endpoint must not contain custom ports or credentials.".to_string(),
        ));
    }
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return Err(AppError::Validation(
            "Gemini API endpoint must not carry query parameters.".to_string(),
        ));
    }
    if !parsed.path().starts_with("/v1beta/models/") {
        return Err(AppError::Validation(
            "Gemini API endpoint path is outside /v1beta/models/.".to_string(),
        ));
    }

    Ok(parsed)
}

/// Validates user-submitted English lookup word input.
pub fn validate_lookup_word(raw_word: &str) -> Result<String, AppError> {
    if raw_word.chars().any(char::is_control) {
        return Err(AppError::Validation(
            "Please enter a single-line English word without control characters.".to_string(),
        ));
    }
    let normalized = raw_word.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.is_empty() {
        return Err(AppError::Validation(
            "Please enter an English word to look up.".to_string(),
        ));
    }
    if normalized.chars().count() > MAX_WORD_LENGTH {
        return Err(AppError::Validation(format!(
            "Please enter a word or short phrase under {MAX_WORD_LENGTH} characters."
        )));
    }
    Ok(normalized)
}

fn build_http_client() -> Result<Client, AppError> {
    Client::builder()
        .timeout(GEMINI_REQUEST_TIMEOUT)
        .https_only(true)
        .build()
        .map_err(|err| AppError::GeminiNetwork(err.to_string()))
}

fn build_model_url(model_id: &str, suffix: &str) -> Result<Url, AppError> {
    let valid_model = validate_free_tier_model(model_id)?;
    if valid_model.contains('/') || valid_model.contains("..") || valid_model.contains('?') {
        return Err(AppError::Validation("Invalid model identifier.".to_string()));
    }
    let raw = format!("https://{GEMINI_API_HOST}/v1beta/models/{valid_model}{suffix}");
    validate_gemini_url(&raw)
}

fn map_reqwest_error(err: reqwest::Error) -> AppError {
    if err.is_timeout() {
        AppError::GeminiTimeout
    } else if err.is_connect() {
        AppError::GeminiNetwork(
            "Could not connect to Google Gemini API. Check your internet connection.".to_string(),
        )
    } else {
        AppError::GeminiNetwork(
            "Network request to Gemini failed before a response was received.".to_string(),
        )
    }
}

fn extract_api_error_message(body: &str) -> Option<String> {
    serde_json::from_str::<GeminiErrorEnvelope>(body)
        .ok()
        .and_then(|env| env.error)
        .and_then(|detail| detail.message)
        .map(|msg| msg.trim().to_string())
        .filter(|msg| !msg.is_empty())
}

fn map_http_error(status: StatusCode, body: &str) -> AppError {
    let code = status.as_u16();
    let detail = extract_api_error_message(body).unwrap_or_else(|| status.to_string());

    match code {
        401 | 403 => AppError::GeminiAuth(code),
        404 => AppError::GeminiModelUnavailable(code),
        429 => AppError::GeminiRateLimited,
        503 => AppError::GeminiUnavailable,
        400 => {
            if detail.to_lowercase().contains("api key") {
                AppError::GeminiAuth(code)
            } else {
                AppError::GeminiBadRequest(code, detail)
            }
        }
        _ => AppError::GeminiBadRequest(code, detail),
    }
}

fn strip_optional_json_fences(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("```json") {
        if let Some(inner) = rest.strip_suffix("```") {
            return inner.trim();
        }
    }
    if let Some(rest) = trimmed.strip_prefix("```") {
        if let Some(inner) = rest.strip_suffix("```") {
            return inner.trim();
        }
    }
    trimmed
}

pub(crate) fn parse_lookup_response_body(
    body: &str,
    model_used: &str,
) -> Result<WordLookupResult, AppError> {
    let parsed: GeminiApiResponse = serde_json::from_str(body)
        .map_err(|err| AppError::GeminiInvalidResponse(format!("Malformed API JSON: {err}")))?;

    if let Some(feedback) = parsed.prompt_feedback {
        if let Some(reason) = feedback.block_reason {
            return Err(AppError::GeminiInvalidResponse(format!(
                "Request blocked by Gemini safety filter ({reason})."
            )));
        }
    }

    let candidate = parsed.candidates.into_iter().next().ok_or_else(|| {
        AppError::GeminiInvalidResponse("Gemini returned no candidate answers.".to_string())
    })?;

    if let Some(reason) = candidate.finish_reason.as_deref() {
        if matches!(reason, "SAFETY" | "RECITATION" | "PROHIBITED_CONTENT" | "BLOCKLIST") {
            return Err(AppError::GeminiInvalidResponse(format!(
                "Response stopped by Gemini policy ({reason})."
            )));
        }
    }

    let text = candidate
        .content
        .map(|content| {
            content
                .parts
                .into_iter()
                .filter_map(|p| p.text)
                .collect::<Vec<_>>()
                .join("")
        })
        .unwrap_or_default();

    let clean_json = strip_optional_json_fences(&text);
    if clean_json.is_empty() {
        return Err(AppError::GeminiInvalidResponse(
            "Gemini returned an empty response.".to_string(),
        ));
    }

    let payload: RawGeminiLookupPayload = serde_json::from_str(clean_json).map_err(|err| {
        AppError::GeminiInvalidResponse(format!("Structured output did not match schema: {err}"))
    })?;

    payload.into_validated(model_used)
}

/// Tests an API key against `GET /v1beta/models/{model}` without consuming generation quota.
pub async fn verify_api_key_with_model(api_key: &str, model_id: &str) -> Result<(), AppError> {
    let url = build_model_url(model_id, "")?;
    let client = build_http_client()?;

    let response = client
        .get(url)
        .header("x-goog-api-key", api_key)
        .send()
        .await
        .map_err(map_reqwest_error)?;

    let status = response.status();
    if status.is_success() {
        return Ok(());
    }

    let body = response.text().await.unwrap_or_default();
    Err(map_http_error(status, &body))
}

/// Calls Gemini `generateContent` to look up an English word with structured JSON output.
pub async fn lookup_english_word(
    api_key: &str,
    model_id: &str,
    raw_word: &str,
) -> Result<WordLookupResult, AppError> {
    let word = validate_lookup_word(raw_word)?;
    let valid_model = validate_free_tier_model(model_id)?;
    let url = build_model_url(&valid_model, ":generateContent")?;
    let payload = build_lookup_request_body(&word);
    let client = build_http_client()?;

    let response = client
        .post(url)
        .header("x-goog-api-key", api_key)
        .json(&payload)
        .send()
        .await
        .map_err(map_reqwest_error)?;

    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|_| AppError::GeminiInvalidResponse("Failed to read response body.".to_string()))?;

    if !status.is_success() {
        return Err(map_http_error(status, &body));
    }

    parse_lookup_response_body(&body, &valid_model)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_gemini_endpoint_strictly() {
        assert!(validate_gemini_url(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-4-hydrogen:generateContent"
        )
        .is_ok());

        assert!(validate_gemini_url(
            "http://generativelanguage.googleapis.com/v1beta/models/gemini-4-hydrogen:generateContent"
        )
        .is_err());
        assert!(validate_gemini_url(
            "https://evil.example.com/v1beta/models/gemini-4-hydrogen:generateContent"
        )
        .is_err());
        assert!(validate_gemini_url(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-4-hydrogen?key=secret"
        )
        .is_err());
        assert!(validate_gemini_url(
            "https://generativelanguage.googleapis.com/other/path"
        )
        .is_err());
    }

    #[test]
    fn validates_and_normalizes_lookup_word() {
        assert!(validate_lookup_word("   ").is_err());
        assert!(validate_lookup_word("hello\nworld").is_err());
        assert_eq!(validate_lookup_word("  resilient  ").unwrap(), "resilient");
    }

    #[test]
    fn maps_http_status_codes_accurately() {
        assert!(matches!(
            map_http_error(StatusCode::UNAUTHORIZED, "{}"),
            AppError::GeminiAuth(401)
        ));
        assert!(matches!(
            map_http_error(StatusCode::FORBIDDEN, "{}"),
            AppError::GeminiAuth(403)
        ));
        assert!(matches!(
            map_http_error(StatusCode::NOT_FOUND, "{}"),
            AppError::GeminiModelUnavailable(404)
        ));
        assert!(matches!(
            map_http_error(StatusCode::TOO_MANY_REQUESTS, "{}"),
            AppError::GeminiRateLimited
        ));
        assert!(matches!(
            map_http_error(StatusCode::SERVICE_UNAVAILABLE, "{}"),
            AppError::GeminiUnavailable
        ));
        assert!(matches!(
            map_http_error(
                StatusCode::BAD_REQUEST,
                r#"{"error":{"message":"API key not valid. Please pass a valid API key."}}"#
            ),
            AppError::GeminiAuth(400)
        ));
    }

    #[test]
    fn parses_valid_gemini_response_json() {
        let body = r#"{
          "candidates": [
            {
              "content": {
                "parts": [
                  {
                    "text": "{\"word\":\"curious\",\"pronunciation\":\"/ˈkjʊə.ri.əs/\",\"partOfSpeech\":\"adjective\",\"marathiMeaning\":\"उत्सुक, जिज्ञासू\",\"marathiExplanation\":\"एखादी नवीन गोष्ट जाणून घेण्याची किंवा शिकण्याची तीव्र इच्छा असलेला.\",\"englishExplanation\":\"Eager to know or learn something new.\",\"exampleSentence\":\"The curious child asked many questions about the stars.\"}"
                  }
                ]
              },
              "finishReason": "STOP"
            }
          ]
        }"#;

        let res = parse_lookup_response_body(body, "gemini-4-hydrogen").unwrap();
        assert_eq!(res.word, "curious");
        assert_eq!(res.pronunciation.as_deref(), Some("/ˈkjʊə.ri.əs/"));
        assert_eq!(res.part_of_speech, "adjective");
        assert_eq!(res.marathi_meaning, "उत्सुक, जिज्ञासू");
        assert_eq!(res.model_used, "gemini-4-hydrogen");
    }

    #[test]
    fn rejects_empty_or_blocked_gemini_response() {
        let blocked = r#"{"promptFeedback":{"blockReason":"SAFETY"}}"#;
        assert!(matches!(
            parse_lookup_response_body(blocked, "gemini-4-hydrogen"),
            Err(AppError::GeminiInvalidResponse(_))
        ));

        let empty_candidates = r#"{"candidates":[]}"#;
        assert!(matches!(
            parse_lookup_response_body(empty_candidates, "gemini-4-hydrogen"),
            Err(AppError::GeminiInvalidResponse(_))
        ));
    }
}
