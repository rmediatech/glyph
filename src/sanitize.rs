// ==============================================================================
// Sovereign Glyph Engine - Input Sanitization & Threat Neutralization
// Defends against ANSI poisoning, allocation bombs, and control byte attacks
// ==============================================================================

/// Maximum allowed input length for queries or shortcodes (prevents allocation bombs)
pub const MAX_INPUT_LENGTH: usize = 4096;

pub fn sanitize_input(input: &str) -> String {
    sovereign_sanitize::scrub_ansi_bounded(input, true, MAX_INPUT_LENGTH)
}

/// Neutralizes spreadsheet formula injection payloads for exported logs or data
pub fn neutralize_formula(input: &str) -> String {
    if input.trim_start_matches(' ').starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{input}")
    } else {
        input.to_string()
    }
}
