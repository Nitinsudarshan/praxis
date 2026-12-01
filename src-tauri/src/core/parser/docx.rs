use crate::core::error::{PraxisError, Result};
use quick_xml::events::Event;
use quick_xml::Reader;
use std::io::{Cursor, Read};
use zip::ZipArchive;

/// Extracts text from a `.docx` file locally by reading `word/document.xml`
/// (and optional headers) inside the OOXML zip archive.
pub fn extract_docx_text(bytes: &[u8]) -> Result<(String, Option<String>)> {
    let cursor = Cursor::new(bytes);
    let mut archive = ZipArchive::new(cursor).map_err(|e| {
        PraxisError::Parse(format!("Invalid DOCX archive: {e}"))
    })?;

    let mut sections: Vec<String> = Vec::new();

    // Extract header text first if present (resumes often place contact info in header1.xml)
    for header_name in ["word/header1.xml", "word/header2.xml"] {
        if let Ok(mut file) = archive.by_name(header_name) {
            let mut xml = String::new();
            if file.read_to_string(&mut xml).is_ok() {
                let text = extract_word_xml_text(&xml)?;
                if !text.trim().is_empty() {
                    sections.push(text);
                }
            }
        }
    }

    let mut document_xml = String::new();
    {
        let mut doc_file = archive.by_name("word/document.xml").map_err(|_| {
            PraxisError::Parse("DOCX archive is missing word/document.xml".to_string())
        })?;
        doc_file.read_to_string(&mut document_xml)?;
    }

    let body_text = extract_word_xml_text(&document_xml)?;
    sections.push(body_text);

    let combined = sections.join("\n").trim().to_string();
    if combined.is_empty() {
        Ok((
            String::new(),
            Some("DOCX file contained no readable text. Original document was preserved.".to_string()),
        ))
    } else {
        Ok((combined, None))
    }
}

fn extract_word_xml_text(xml: &str) -> Result<String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut paragraphs: Vec<String> = Vec::new();
    let mut current_para = String::new();
    let mut in_text = false;
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let name = e.local_name();
                match name.as_ref() {
                    "t" => in_text = true,
                    "tab" => current_para.push(' '),
                    "br" | "cr" => current_para.push('\n'),
                    _ => {}
                }
            }
            Ok(Event::Empty(ref e)) => {
                let name = e.local_name();
                match name.as_ref() {
                    "tab" => current_para.push(' '),
                    "br" | "cr" => current_para.push('\n'),
                    _ => {}
                }
            }
            Ok(Event::Text(e)) => {
                if in_text {
                    let raw = e.xml10_content();
                    match quick_xml::escape::unescape(&raw) {
                        Ok(decoded) => current_para.push_str(&decoded),
                        Err(_) => current_para.push_str(&raw),
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                let name = e.local_name();
                match name.as_ref() {
                    "t" => in_text = false,
                    "tc" => {
                        if !current_para.ends_with(' ') && !current_para.is_empty() {
                            current_para.push_str(" | ");
                        }
                    }
                    "p" => {
                        let trimmed = current_para.trim().trim_end_matches('|').trim().to_string();
                        if !trimmed.is_empty() {
                            paragraphs.push(trimmed);
                        }
                        current_para.clear();
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => {
                return Err(PraxisError::Parse(format!("Malformed DOCX XML: {e}")));
            }
            _ => {}
        }
        buf.clear();
    }

    if !current_para.trim().is_empty() {
        paragraphs.push(current_para.trim().to_string());
    }

    Ok(paragraphs.join("\n"))
}
