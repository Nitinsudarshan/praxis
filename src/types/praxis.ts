export type SourceType =
  | "resume_pdf"
  | "resume_docx"
  | "professional_doc_pdf"
  | "professional_doc_docx"
  | "linkedin_pdf"
  | "linkedin_url"
  | "manual";

export type AttributionKind =
  | "extracted_explicit"
  | "extracted_inferred"
  | "user_confirmed";

export type SkillCategory =
  | "technical"
  | "functional"
  | "tools"
  | "certification";

export interface SourceDocument {
  id: string;
  original_filename: string;
  source_type: SourceType;
  mime_type: string;
  sha256: string;
  file_size: number;
  raw_text: string;
  parse_status: string;
  parse_notes: string | null;
  is_active: boolean;
  replaced_by_id: string | null;
  uploaded_at: string;
}

export interface ProfileAttribute {
  field_key: string;
  value: string;
  source_document_id: string | null;
  attribution_kind: AttributionKind;
  confidence: number;
  needs_review: boolean;
  created_at: string;
  updated_at: string;
}

export interface WorkExperience {
  id: string;
  organization: string;
  designation: string;
  start_date: string | null;
  end_date: string | null;
  is_current: boolean;
  industry: string | null;
  responsibilities: string[];
  achievements: string[];
  projects: string[];
  source_document_id: string | null;
  attribution_kind: AttributionKind;
  confidence: number;
  needs_review: boolean;
  created_at: string;
  updated_at: string;
}

export interface Education {
  id: string;
  institution: string;
  qualification: string;
  field_of_study: string | null;
  start_date: string | null;
  end_date: string | null;
  source_document_id: string | null;
  attribution_kind: AttributionKind;
  confidence: number;
  needs_review: boolean;
  created_at: string;
  updated_at: string;
}

export interface SkillItem {
  id: string;
  name: string;
  category: SkillCategory;
  source_document_id: string | null;
  attribution_kind: AttributionKind;
  confidence: number;
  needs_review: boolean;
  created_at: string;
  updated_at: string;
}

export interface ProfileConflict {
  id: string;
  field_key: string;
  existing_value: string;
  existing_source_document_id: string | null;
  candidate_value: string;
  candidate_source_document_id: string | null;
  candidate_confidence: number;
  status: string;
  created_at: string;
  resolved_at: string | null;
}

export interface AppSettings {
  data_dir: string;
  db_path: string;
  documents_dir: string;
  log_path: string;
  onboarding_completed: boolean;
  offline_mode_enforced: boolean;
}

export interface ProfileSnapshot {
  attributes: ProfileAttribute[];
  experiences: WorkExperience[];
  educations: Education[];
  skills: SkillItem[];
  documents: SourceDocument[];
  conflicts: ProfileConflict[];
  extracted_facts_count: number;
  settings: AppSettings;
}

export interface UploadResult {
  document: SourceDocument;
  facts_extracted: number;
  conflicts_detected: number;
  experiences_added: number;
  educations_added: number;
  skills_added: number;
}

export interface WorkExperienceInput {
  id?: string | null;
  organization: string;
  designation: string;
  start_date?: string | null;
  end_date?: string | null;
  is_current: boolean;
  industry?: string | null;
  responsibilities: string[];
  achievements: string[];
  projects: string[];
}

export interface EducationInput {
  id?: string | null;
  institution: string;
  qualification: string;
  field_of_study?: string | null;
  start_date?: string | null;
  end_date?: string | null;
}

export interface SkillInput {
  id?: string | null;
  name: string;
  category: SkillCategory;
}

export interface BackupManifest {
  app: string;
  schema_version: number;
  created_at: string;
  document_count: number;
}
