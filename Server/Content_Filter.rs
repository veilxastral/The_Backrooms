//! Input validation, room code generation, profanity masking, and rate limiting.

use backrooms_core::proto::PlayerInput;
use rand::Rng;
use std::time::Instant;

pub const ROOM_CODE_LEN: usize = 6;
pub const MAX_PLAYER_NAME_LEN: usize = 24;
pub const MAX_ROOM_NAME_LEN: usize = 40;
pub const MAX_CHAT_LEN: usize = 240;

/// Uppercase alphanumeric alphabet excluding ambiguous glyphs (I, O, 0, 1).
const ROOM_CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

const PROFANITY_LIST: &[&str] = &[
    "fuck",
    "fucker",
    "fucking",
    "shit",
    "bullshit",
    "bitch",
    "asshole",
    "bastard",
    "cunt",
    "dick",
    "pussy",
    "slut",
    "whore",
    "nigger",
    "nigga",
    "faggot",
    "retard",
    "kys",
    "siktir",
    "orospu",
    "pic",
    "amk",
    "yarrak",
    "gavat",
];

/// Generates a 6-character readable room code (e.g. `BLM482`).
pub fn generate_room_code() -> String {
    let mut rng = rand::rng();
    let mut out = String::with_capacity(ROOM_CODE_LEN);
    for _ in 0..ROOM_CODE_LEN {
        let idx = rng.random_range(0..ROOM_CODE_ALPHABET.len());
        out.push(ROOM_CODE_ALPHABET[idx] as char);
    }
    out
}

/// Normalizes a user-supplied room code for case-insensitive lookup.
pub fn normalize_room_code(raw: &str) -> String {
    raw.trim().to_ascii_uppercase()
}

/// Strips control characters and collapses runs of whitespace into a single space.
fn clean_single_line(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut last_was_space = false;
    for ch in raw.chars() {
        if ch.is_control() {
            continue;
        }
        if ch.is_whitespace() {
            if !out.is_empty() && !last_was_space {
                out.push(' ');
                last_was_space = true;
            }
        } else {
            out.push(ch);
            last_was_space = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

/// Masks profanity case-insensitively on alphanumeric word boundaries.
pub fn filter_profanity(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut word = String::new();

    let flush_word = |w: &mut String, out: &mut String| {
        if w.is_empty() {
            return;
        }
        let lower = w.to_lowercase();
        if PROFANITY_LIST.contains(&lower.as_str()) {
            for _ in w.chars() {
                out.push('*');
            }
        } else {
            out.push_str(w);
        }
        w.clear();
    };

    for ch in text.chars() {
        if ch.is_alphanumeric() {
            word.push(ch);
        } else {
            flush_word(&mut word, &mut result);
            result.push(ch);
        }
    }
    flush_word(&mut word, &mut result);
    result
}

/// Sanitizes a player display name, falling back to `"Explorer"` when blank.
pub fn sanitize_player_name(raw: &str) -> String {
    let cleaned = clean_single_line(raw);
    if cleaned.is_empty() {
        return "Explorer".to_string();
    }
    let truncated: String = cleaned.chars().take(MAX_PLAYER_NAME_LEN).collect();
    filter_profanity(truncated.trim())
}

/// Validates and sanitizes a room name (1..=40 characters after trimming).
pub fn validate_room_name(raw: &str) -> Result<String, &'static str> {
    let cleaned = clean_single_line(raw);
    let len = cleaned.chars().count();
    if len == 0 {
        return Err("Room name cannot be empty.");
    }
    if len > MAX_ROOM_NAME_LEN {
        return Err("Room name must be at most 40 characters.");
    }
    Ok(filter_profanity(&cleaned))
}

/// Sanitizes a chat message, capping length to 240 Unicode scalar values and masking profanity.
pub fn sanitize_chat_message(raw: &str) -> Result<String, &'static str> {
    let cleaned = clean_single_line(raw);
    if cleaned.is_empty() {
        return Err("Message cannot be empty.");
    }
    let capped: String = cleaned.chars().take(MAX_CHAT_LEN).collect();
    Ok(filter_profanity(capped.trim()))
}

/// Guards authoritative simulation inputs against NaN, infinity, and out-of-range values.
pub fn sanitize_input(mut input: PlayerInput) -> PlayerInput {
    input.move_x = if input.move_x.is_finite() {
        input.move_x.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    input.move_z = if input.move_z.is_finite() {
        input.move_z.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    input.yaw = if input.yaw.is_finite() {
        input.yaw.rem_euclid(std::f32::consts::TAU)
    } else {
        0.0
    };
    input.pitch = if input.pitch.is_finite() {
        input.pitch.clamp(-1.38, 1.38)
    } else {
        0.0
    };
    input
}

/// Simple token-bucket rate limiter protecting chat and WebSocket ingress from spam bursts.
#[derive(Clone, Debug)]
pub struct TokenBucket {
    capacity: f64,
    tokens: f64,
    refill_per_sec: f64,
    last_refill: Instant,
}

impl TokenBucket {
    pub fn new(capacity: f64, refill_per_sec: f64) -> Self {
        Self {
            capacity,
            tokens: capacity,
            refill_per_sec,
            last_refill: Instant::now(),
        }
    }

    pub fn try_consume(&mut self, cost: f64) -> bool {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_refill).as_secs_f64();
        self.last_refill = now;
        self.tokens = (self.tokens + elapsed * self.refill_per_sec).min(self.capacity);
        if self.tokens >= cost {
            self.tokens -= cost;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_code_format_excludes_ambiguous_chars() {
        for _ in 0..200 {
            let code = generate_room_code();
            assert_eq!(code.len(), ROOM_CODE_LEN);
            for ch in code.chars() {
                assert!(ch.is_ascii_uppercase() || ch.is_ascii_digit());
                assert!(!matches!(ch, 'I' | 'O' | '0' | '1'));
            }
        }
    }

    #[test]
    fn profanity_filter_respects_word_boundaries() {
        assert_eq!(filter_profanity("class assassin"), "class assassin");
        assert_eq!(filter_profanity("what the Fuck!"), "what the ****!");
        assert_eq!(filter_profanity("SHIT happens"), "**** happens");
    }

    #[test]
    fn chat_length_is_capped_at_240_chars() {
        let long = "a".repeat(320);
        let res = sanitize_chat_message(&long).unwrap();
        assert_eq!(res.chars().count(), MAX_CHAT_LEN);
    }

    #[test]
    fn room_name_validation_rejects_blank_and_oversized() {
        assert!(validate_room_name("   \n\t  ").is_err());
        assert!(validate_room_name(&"x".repeat(MAX_ROOM_NAME_LEN + 1)).is_err());
        assert_eq!(validate_room_name("  Liminal   Squad  ").unwrap(), "Liminal Squad");
    }

    #[test]
    fn input_sanitizer_neutralizes_nan_and_inf() {
        let input = PlayerInput {
            move_x: f32::NAN,
            move_z: f32::INFINITY,
            yaw: f32::NEG_INFINITY,
            pitch: 99.0,
            ..Default::default()
        };
        let cleaned = sanitize_input(input);
        assert_eq!(cleaned.move_x, 0.0);
        assert_eq!(cleaned.move_z, 0.0);
        assert_eq!(cleaned.yaw, 0.0);
        assert_eq!(cleaned.pitch, 1.38);
    }

    #[test]
    fn token_bucket_enforces_burst_limit() {
        let mut bucket = TokenBucket::new(3.0, 0.01);
        assert!(bucket.try_consume(1.0));
        assert!(bucket.try_consume(1.0));
        assert!(bucket.try_consume(1.0));
        assert!(!bucket.try_consume(1.0));
    }
}
