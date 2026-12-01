use crate::core::error::{PraxisError, Result};
use once_cell::sync::Lazy;
use regex::Regex;

static SPACED_CAP_HEADING_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\b(?:[A-Z]\s){3,}[A-Z]\b").expect("valid spaced heading regex"));

static BROKEN_UPPER_WORD_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\b([B-HJ-Z])\s([a-z]{2,})").expect("valid broken upper regex"));

static COMMON_SHORT_WORDS: &[&str] = &[
    "a", "i", "am", "an", "as", "at", "be", "by", "do", "go", "he", "if", "in", "is", "it",
    "me", "my", "no", "of", "on", "or", "so", "to", "up", "us", "we", "ai", "ux", "ui", "hr",
    "qa", "bi", "it", "ml", "pm", "vp", "uk", "us", "tx", "ca", "ny", "wa", "il", "fl", "ga",
];

/// Extracts text from PDF bytes locally using both `lopdf` and `pdf-extract`,
/// choosing whichever produces cleaner word integrity (avoiding kerning-split words
/// like "B usin ess A n alytics" common in Google Docs / Word PDFs).
pub fn extract_pdf_text(bytes: &[u8]) -> Result<(String, Option<String>)> {
    if !bytes.starts_with(b"%PDF") {
        return Err(PraxisError::Parse(
            "File does not appear to be a valid PDF document.".to_string(),
        ));
    }

    let lopdf_text = extract_via_lopdf(bytes).map(|t| normalize_text(&t));
    let pdf_extract_text = match std::panic::catch_unwind(|| pdf_extract::extract_text_from_mem(bytes)) {
        Ok(Ok(t)) => Some(normalize_text(&t)),
        _ => None,
    };

    let chosen = match (lopdf_text, pdf_extract_text) {
        (Some(a), Some(b)) => {
            let a_clean = repair_kerning_artifacts(&a);
            let b_clean = repair_kerning_artifacts(&b);
            if a_clean.trim().is_empty() {
                Some(b_clean)
            } else if b_clean.trim().is_empty()
                || (fragmentation_score(&a_clean) <= fragmentation_score(&b_clean)
                    && a_clean.len() >= b_clean.len() / 2)
            {
                Some(a_clean)
            } else {
                Some(b_clean)
            }
        }
        (Some(a), None) => Some(repair_kerning_artifacts(&a)),
        (None, Some(b)) => Some(repair_kerning_artifacts(&b)),
        (None, None) => None,
    };

    match chosen {
        Some(text) if !text.trim().is_empty() => Ok((text, None)),
        Some(_) => Ok((
            String::new(),
            Some(
                "No selectable text was found in this PDF (it may be a scanned image). Original document was preserved; you can enter details manually."
                    .to_string(),
            ),
        )),
        None => Ok((
            String::new(),
            Some(
                "Could not extract text automatically from this PDF. Original document was preserved."
                    .to_string(),
            ),
        )),
    }
}

fn extract_via_lopdf(bytes: &[u8]) -> Option<String> {
    let doc = lopdf::Document::load_mem(bytes).ok()?;
    let pages: Vec<u32> = doc.get_pages().keys().copied().collect();
    if pages.is_empty() {
        return None;
    }
    doc.extract_text(&pages).ok()
}

fn normalize_text(input: &str) -> String {
    input
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Computes a lower-is-better fragmentation score based on the proportion of
/// suspicious 1-2 character non-word tokens (e.g., "B usin ess A n alytics").
pub(crate) fn fragmentation_score(text: &str) -> f64 {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    if tokens.is_empty() {
        return 1.0;
    }
    let suspicious = tokens
        .iter()
        .filter(|t| {
            let clean = t.trim_matches(|c: char| !c.is_alphabetic());
            if clean.is_empty() || clean.len() > 2 {
                return false;
            }
            let lower = clean.to_ascii_lowercase();
            !COMMON_SHORT_WORDS.contains(&lower.as_str())
        })
        .count();
    suspicious as f64 / tokens.len() as f64
}

/// Repairs common PDF kerning-split artifacts without disturbing normal prose.
pub(crate) fn repair_kerning_artifacts(text: &str) -> String {
    let frag = fragmentation_score(text);
    text.lines()
        .map(|line| {
            let mut repaired = line.to_string();

            // 1. Repair spaced uppercase headings like "W O R K  E X P E R I E N C E"
            if SPACED_CAP_HEADING_RE.is_match(&repaired) {
                repaired = SPACED_CAP_HEADING_RE
                    .replace_all(&repaired, |caps: &regex::Captures<'_>| {
                        caps[0].replace(' ', "")
                    })
                    .into_owned();
            }

            // 2. Repair single non-word leading capital split from its lowercase stem ("B usiness" -> "Business")
            repaired = BROKEN_UPPER_WORD_RE
                .replace_all(&repaired, "$1$2")
                .into_owned();

            // 3. When the overall document exhibits heavy kerning fragmentation, merge stray 1-letter lowercase splits
            if frag > 0.06 {
                repaired = repair_fragmented_line(&repaired);
            }

            repaired
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn repair_fragmented_line(line: &str) -> String {
    let tokens: Vec<&str> = line.split(' ').collect();
    let mut out: Vec<String> = Vec::with_capacity(tokens.len());
    let mut i = 0;

    while i < tokens.len() {
        let tok = tokens[i];
        if tok.is_empty() {
            i += 1;
            continue;
        }
        // Merge a lone non-word 1-letter lowercase fragment into its neighbor (e.g. "A n alytics" -> "Analytics")
        if tok.len() == 1
            && tok.chars().all(|c| c.is_ascii_lowercase())
            && tok != "a"
            && !out.is_empty()
        {
            if let Some(prev) = out.last_mut() {
                if prev.chars().all(|c| c.is_ascii_alphabetic()) {
                    prev.push_str(tok);
                    if i + 1 < tokens.len()
                        && tokens[i + 1]
                            .chars()
                            .next()
                            .map(|c| c.is_ascii_lowercase())
                            .unwrap_or(false)
                    {
                        prev.push_str(tokens[i + 1]);
                        i += 2;
                        continue;
                    }
                    i += 1;
                    continue;
                }
            }
        }
        out.push(tok.to_string());
        i += 1;
    }

    out.join(" ")
}
