use crate::core::error::{PraxisError, Result};

/// Extracts text from PDF bytes locally using `pdf-extract`.
/// Returns `(extracted_text, optional_warning_note)`.
pub fn extract_pdf_text(bytes: &[u8]) -> Result<(String, Option<String>)> {
    if !bytes.starts_with(b"%PDF") {
        return Err(PraxisError::Parse(
            "File does not appear to be a valid PDF document.".to_string(),
        ));
    }

    match std::panic::catch_unwind(|| pdf_extract::extract_text_from_mem(bytes)) {
        Ok(Ok(text)) => {
            let normalized = normalize_text(&text);
            if normalized.trim().is_empty() {
                Ok((
                    String::new(),
                    Some(
                        "No selectable text was found in this PDF (it may be a scanned image). Original document was preserved; you can enter details manually."
                            .to_string(),
                    ),
                ))
            } else {
                Ok((normalized, None))
            }
        }
        Ok(Err(err)) => Ok((
            String::new(),
            Some(format!(
                "Could not extract text automatically from this PDF ({err}). Original document was preserved."
            )),
        )),
        Err(_) => Ok((
            String::new(),
            Some(
                "PDF text extraction encountered an unsupported structure. Original document was preserved."
                    .to_string(),
            ),
        )),
    }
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
