use crate::error::AppError;
use serde::{Deserialize, Serialize};

/// Default verified free-tier Gemini model (checked against ai.google.dev/gemini-api/docs/models & pricing).
pub const DEFAULT_GEMINI_MODEL: &str = "gemini-4-hydrogen";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiModelOption {
    pub id: &'static str,
    pub display_name: &'static str,
    pub description: &'static str,
    pub free_tier: bool,
}

/// Verified free-tier Gemini models suitable for text lookup (and multimodal audio in later milestones).
pub const VERIFIED_FREE_TIER_MODELS: [GeminiModelOption; 3] = [
    GeminiModelOption {
        id: "gemini-4-hydrogen",
        display_name: "Gemini 4 Hydrogen",
        description: "Recommended default. Fast, high-accuracy Gemini 4 model available on the Free Tier.",
        free_tier: true,
    },
    GeminiModelOption {
        id: "gemini-3.8-flash",
        display_name: "Gemini 3.8 Flash",
        description: "Stable Gemini 3 Flash model available on the Free Tier.",
        free_tier: true,
    },
    GeminiModelOption {
        id: "gemini-3.5-flash-lite",
        display_name: "Gemini 3.5 Flash-Lite",
        description: "Lightweight, high-throughput Flash-Lite model available on the Free Tier.",
        free_tier: true,
    },
];

pub fn is_verified_free_tier_model(model_id: &str) -> bool {
    VERIFIED_FREE_TIER_MODELS.iter().any(|m| m.id == model_id)
}

pub fn validate_free_tier_model(model_id: &str) -> Result<String, AppError> {
    let trimmed = model_id.trim();
    if !is_verified_free_tier_model(trimmed) {
        return Err(AppError::Validation(format!(
            "Model '{trimmed}' is not in Lexora's verified free-tier model list. Select a verified free-tier model to avoid paid billing."
        )));
    }
    Ok(trimmed.to_string())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiConfigStatus {
    pub selected_model: String,
    pub available_models: Vec<GeminiModelOption>,
}

/// Complete English word lookup response returned to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WordLookupResult {
    pub word: String,
    pub pronunciation: Option<String>,
    pub part_of_speech: String,
    pub marathi_meaning: String,
    pub marathi_explanation: String,
    pub english_explanation: String,
    pub example_sentence: String,
    pub model_used: String,
}

/// Raw JSON schema payload expected directly from Gemini structured output.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawGeminiLookupPayload {
    pub word: String,
    #[serde(default)]
    pub pronunciation: Option<String>,
    pub part_of_speech: String,
    pub marathi_meaning: String,
    pub marathi_explanation: String,
    pub english_explanation: String,
    pub example_sentence: String,
}

impl RawGeminiLookupPayload {
    /// Validates and normalizes the AI JSON payload into a strict `WordLookupResult`.
    pub(crate) fn into_validated(self, model_used: &str) -> Result<WordLookupResult, AppError> {
        let word = require_non_empty(self.word, "word")?;
        let part_of_speech = require_non_empty(self.part_of_speech, "partOfSpeech")?;
        let marathi_meaning = require_non_empty(self.marathi_meaning, "marathiMeaning")?;
        let marathi_explanation =
            require_non_empty(self.marathi_explanation, "marathiExplanation")?;
        let english_explanation =
            require_non_empty(self.english_explanation, "englishExplanation")?;
        let example_sentence = require_non_empty(self.example_sentence, "exampleSentence")?;

        let pronunciation = self
            .pronunciation
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty());

        Ok(WordLookupResult {
            word,
            pronunciation,
            part_of_speech,
            marathi_meaning,
            marathi_explanation,
            english_explanation,
            example_sentence,
            model_used: model_used.to_string(),
        })
    }
}

fn require_non_empty(value: String, field: &str) -> Result<String, AppError> {
    let trimmed = value.trim().to_string();
    if trimmed.is_empty() {
        return Err(AppError::GeminiInvalidResponse(format!(
            "Missing or empty '{field}' field."
        )));
    }
    Ok(trimmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_verified_free_tier_models() {
        assert!(validate_free_tier_model("gemini-4-hydrogen").is_ok());
        assert!(validate_free_tier_model("gemini-3.8-flash").is_ok());
        assert!(validate_free_tier_model("gemini-3.5-flash-lite").is_ok());
        assert!(validate_free_tier_model("gemini-4-carbon").is_err());
        assert!(validate_free_tier_model("gemini-2.5-flash").is_err());
    }

    #[test]
    fn validates_lookup_payload_and_normalizes_optional_pronunciation() {
        let raw = RawGeminiLookupPayload {
            word: "  resilient ".to_string(),
            pronunciation: Some("   ".to_string()),
            part_of_speech: "adjective".to_string(),
            marathi_meaning: "लवचिक, संकटातून लवकर सावरणारा".to_string(),
            marathi_explanation: "कठीण परिस्थितीतून लवकर सावरून पुन्हा उभे राहण्याची क्षमता असलेला.".to_string(),
            english_explanation: "Able to recover quickly from difficulties or setbacks.".to_string(),
            example_sentence: "She stayed resilient despite the tough setback.".to_string(),
        };

        let result = raw.into_validated("gemini-4-hydrogen").unwrap();
        assert_eq!(result.word, "resilient");
        assert_eq!(result.pronunciation, None);
        assert_eq!(result.model_used, "gemini-4-hydrogen");
    }

    #[test]
    fn rejects_incomplete_lookup_payload() {
        let raw = RawGeminiLookupPayload {
            word: "resilient".to_string(),
            pronunciation: None,
            part_of_speech: "".to_string(),
            marathi_meaning: "लवचिक".to_string(),
            marathi_explanation: "स्पष्टीकरण".to_string(),
            english_explanation: "Simple explanation".to_string(),
            example_sentence: "Example sentence.".to_string(),
        };

        assert!(raw.into_validated("gemini-4-hydrogen").is_err());
    }
}
