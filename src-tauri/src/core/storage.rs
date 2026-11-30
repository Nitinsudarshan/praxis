use crate::core::error::{PraxisError, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct DocumentVault {
    documents_dir: PathBuf,
}

impl DocumentVault {
    pub fn new(data_dir: &Path) -> Result<Self> {
        let documents_dir = data_dir.join("documents");
        fs::create_dir_all(&documents_dir)?;
        Ok(Self { documents_dir })
    }

    pub fn documents_dir(&self) -> &Path {
        &self.documents_dir
    }

    pub fn store_bytes(
        &self,
        doc_id: &str,
        extension: &str,
        bytes: &[u8],
    ) -> Result<(String, String, u64)> {
        fs::create_dir_all(&self.documents_dir)?;
        let clean_ext = extension
            .trim_start_matches('.')
            .to_ascii_lowercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect::<String>();
        let rel_name = if clean_ext.is_empty() {
            doc_id.to_string()
        } else {
            format!("{doc_id}.{clean_ext}")
        };
        let target_path = self.documents_dir.join(&rel_name);
        fs::write(&target_path, bytes)?;

        let mut hasher = Sha256::new();
        hasher.update(bytes);
        let sha256 = hex::encode(hasher.finalize());
        Ok((rel_name, sha256, bytes.len() as u64))
    }

    pub fn resolve_path(&self, stored_rel_path: &str) -> PathBuf {
        self.documents_dir.join(stored_rel_path)
    }

    pub fn export_document(&self, stored_rel_path: &str, destination: &Path) -> Result<()> {
        let src = self.resolve_path(stored_rel_path);
        if !src.exists() {
            return Err(PraxisError::NotFound(
                "Stored original document file is missing on disk".to_string(),
            ));
        }
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&src, destination)?;
        Ok(())
    }

    pub fn delete_stored_file(&self, stored_rel_path: &str) -> Result<()> {
        let target = self.resolve_path(stored_rel_path);
        if target.exists() {
            fs::remove_file(target)?;
        }
        Ok(())
    }
}
