use serde_json::{json, Value};

const LOOKUP_SYSTEM_INSTRUCTION: &str = r#"You are Lexora, a clear, friendly English-to-Marathi vocabulary tutor for someone learning English.
Given an English word (or common two-word phrase), return accurate, beginner-friendly dictionary details as JSON matching the required schema.

Rules:
- "word": Return the standard, properly spelled English headword (correct minor accidental casing; preserve standard spelling).
- "pronunciation": Return standard IPA or simple phonetic pronunciation (for example, "/rɪˈzɪl.i.ənt/") if reliably known; otherwise return an empty string "".
- "partOfSpeech": Return the primary part of speech in simple English (e.g., "noun", "verb", "adjective", "adverb", "preposition").
- "marathiMeaning": Return clear, natural Marathi meaning(s) in Devanagari script.
- "marathiExplanation": Explain the word in simple, everyday Marathi (Devanagari script) that is easy to understand.
- "englishExplanation": Explain the word in simple, plain English using easy everyday words.
- "exampleSentence": Provide one natural, realistic English example sentence using the word clearly in context.
- Keep every field accurate, concise, and free of markdown formatting or extra commentary."#;

/// Builds the official Gemini `generateContent` JSON request body with structured output.
pub(crate) fn build_lookup_request_body(word: &str) -> Value {
    json!({
        "systemInstruction": {
            "parts": [
                { "text": LOOKUP_SYSTEM_INSTRUCTION }
            ]
        },
        "contents": [
            {
                "role": "user",
                "parts": [
                    { "text": format!("English word to explain: {word}") }
                ]
            }
        ],
        "generationConfig": {
            "responseMimeType": "application/json",
            "responseJsonSchema": {
                "type": "object",
                "properties": {
                    "word": {
                        "type": "string",
                        "description": "Correct English headword."
                    },
                    "pronunciation": {
                        "type": "string",
                        "description": "Optional IPA or simple phonetic pronunciation if reliably known, otherwise empty string."
                    },
                    "partOfSpeech": {
                        "type": "string",
                        "description": "Primary part of speech such as noun, verb, adjective, or adverb."
                    },
                    "marathiMeaning": {
                        "type": "string",
                        "description": "Concise Marathi meaning in Devanagari script."
                    },
                    "marathiExplanation": {
                        "type": "string",
                        "description": "Simple, learner-friendly explanation in Marathi (Devanagari script)."
                    },
                    "englishExplanation": {
                        "type": "string",
                        "description": "Simple, learner-friendly explanation in plain English."
                    },
                    "exampleSentence": {
                        "type": "string",
                        "description": "One natural everyday English example sentence using the word."
                    }
                },
                "required": [
                    "word",
                    "pronunciation",
                    "partOfSpeech",
                    "marathiMeaning",
                    "marathiExplanation",
                    "englishExplanation",
                    "exampleSentence"
                ],
                "additionalProperties": false
            }
        }
    })
}
