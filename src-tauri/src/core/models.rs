use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    ResumePdf,
    ResumeDocx,
    ProfessionalDocPdf,
    ProfessionalDocDocx,
    LinkedinPdf,
    LinkedinUrl,
    Manual,
}

impl SourceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ResumePdf => "resume_pdf",
            Self::ResumeDocx => "resume_docx",
            Self::ProfessionalDocPdf => "professional_doc_pdf",
            Self::ProfessionalDocDocx => "professional_doc_docx",
            Self::LinkedinPdf => "linkedin_pdf",
            Self::LinkedinUrl => "linkedin_url",
            Self::Manual => "manual",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "resume_pdf" => Self::ResumePdf,
            "resume_docx" => Self::ResumeDocx,
            "professional_doc_pdf" => Self::ProfessionalDocPdf,
            "professional_doc_docx" => Self::ProfessionalDocDocx,
            "linkedin_pdf" => Self::LinkedinPdf,
            "linkedin_url" => Self::LinkedinUrl,
            _ => Self::Manual,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExtractionKind {
    Explicit,
    Inferred,
}

impl ExtractionKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Explicit => "explicit",
            Self::Inferred => "inferred",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "inferred" => Self::Inferred,
            _ => Self::Explicit,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AttributionKind {
    ExtractedExplicit,
    ExtractedInferred,
    UserConfirmed,
}

impl AttributionKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ExtractedExplicit => "extracted_explicit",
            Self::ExtractedInferred => "extracted_inferred",
            Self::UserConfirmed => "user_confirmed",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "extracted_inferred" => Self::ExtractedInferred,
            "user_confirmed" => Self::UserConfirmed,
            _ => Self::ExtractedExplicit,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SkillCategory {
    Technical,
    Functional,
    Tools,
    Certification,
}

impl SkillCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Technical => "technical",
            Self::Functional => "functional",
            Self::Tools => "tools",
            Self::Certification => "certification",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "functional" => Self::Functional,
            "tools" => Self::Tools,
            "certification" => Self::Certification,
            _ => Self::Technical,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceDocument {
    pub id: String,
    pub original_filename: String,
    pub source_type: SourceType,
    pub mime_type: String,
    pub sha256: String,
    pub file_size: u64,
    pub raw_text: String,
    pub parse_status: String,
    pub parse_notes: Option<String>,
    pub is_active: bool,
    pub replaced_by_id: Option<String>,
    pub uploaded_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedFact {
    pub id: String,
    pub source_document_id: String,
    pub field_key: String,
    pub value_json: String,
    pub extraction_kind: ExtractionKind,
    pub confidence: f64,
    pub needs_review: bool,
    pub extracted_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileAttribute {
    pub field_key: String,
    pub value: String,
    pub source_document_id: Option<String>,
    pub attribution_kind: AttributionKind,
    pub confidence: f64,
    pub needs_review: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkExperience {
    pub id: String,
    pub organization: String,
    pub designation: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub is_current: bool,
    pub industry: Option<String>,
    pub responsibilities: Vec<String>,
    pub achievements: Vec<String>,
    pub projects: Vec<String>,
    pub source_document_id: Option<String>,
    pub attribution_kind: AttributionKind,
    pub confidence: f64,
    pub needs_review: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Education {
    pub id: String,
    pub institution: String,
    pub qualification: String,
    pub field_of_study: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub source_document_id: Option<String>,
    pub attribution_kind: AttributionKind,
    pub confidence: f64,
    pub needs_review: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillItem {
    pub id: String,
    pub name: String,
    pub category: SkillCategory,
    pub source_document_id: Option<String>,
    pub attribution_kind: AttributionKind,
    pub confidence: f64,
    pub needs_review: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileConflict {
    pub id: String,
    pub field_key: String,
    pub existing_value: String,
    pub existing_source_document_id: Option<String>,
    pub candidate_value: String,
    pub candidate_source_document_id: Option<String>,
    pub candidate_confidence: f64,
    pub status: String,
    pub created_at: String,
    pub resolved_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub data_dir: String,
    pub db_path: String,
    pub documents_dir: String,
    pub log_path: String,
    pub onboarding_completed: bool,
    pub offline_mode_enforced: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileSnapshot {
    pub attributes: Vec<ProfileAttribute>,
    pub experiences: Vec<WorkExperience>,
    pub educations: Vec<Education>,
    pub skills: Vec<SkillItem>,
    pub documents: Vec<SourceDocument>,
    pub conflicts: Vec<ProfileConflict>,
    pub extracted_facts_count: usize,
    pub settings: AppSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadResult {
    pub document: SourceDocument,
    pub facts_extracted: usize,
    pub conflicts_detected: usize,
    pub experiences_added: usize,
    pub educations_added: usize,
    pub skills_added: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkExperienceInput {
    pub id: Option<String>,
    pub organization: String,
    pub designation: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub is_current: bool,
    pub industry: Option<String>,
    pub responsibilities: Vec<String>,
    pub achievements: Vec<String>,
    pub projects: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EducationInput {
    pub id: Option<String>,
    pub institution: String,
    pub qualification: String,
    pub field_of_study: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillInput {
    pub id: Option<String>,
    pub name: String,
    pub category: SkillCategory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    pub app: String,
    pub schema_version: u32,
    pub created_at: String,
    pub document_count: usize,
}
