pub mod docx;
pub mod pdf;
pub mod structured;

use crate::core::error::{PraxisError, Result};
use crate::core::models::SourceType;
use structured::ParsedResume;

pub struct ExtractedDocument {
    pub raw_text: String,
    pub parse_status: String,
    pub parse_notes: Option<String>,
    pub parsed: ParsedResume,
}

pub fn extract_and_parse(bytes: &[u8], source_type: &SourceType) -> Result<ExtractedDocument> {
    let (raw_text, parse_notes) = match source_type {
        SourceType::ResumePdf | SourceType::LinkedinPdf | SourceType::ProfessionalDocPdf => {
            pdf::extract_pdf_text(bytes)?
        }
        SourceType::ResumeDocx | SourceType::ProfessionalDocDocx => docx::extract_docx_text(bytes)?,
        SourceType::LinkedinUrl | SourceType::Manual => {
            return Err(PraxisError::UnsupportedFormat(
                "Only PDF and DOCX files can be parsed as documents".to_string(),
            ))
        }
    };

    let parsed = structured::parse_resume_text(&raw_text, source_type);
    let parse_status = if raw_text.trim().is_empty() {
        "needs_manual_entry".to_string()
    } else if parse_notes.is_some() {
        "parsed_with_warnings".to_string()
    } else {
        "parsed".to_string()
    };

    Ok(ExtractedDocument {
        raw_text,
        parse_status,
        parse_notes,
        parsed,
    })
}
