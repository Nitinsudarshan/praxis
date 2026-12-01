import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import type {
  BackupManifest,
  Education,
  EducationInput,
  ProfileAttribute,
  ProfileSnapshot,
  SkillInput,
  SkillItem,
  SourceType,
  UploadResult,
  WorkExperience,
  WorkExperienceInput,
} from "../types/praxis";

export const api = {
  getProfileSnapshot: () => invoke<ProfileSnapshot>("get_profile_snapshot"),

  uploadDocumentPath: (
    path: string,
    sourceType: SourceType,
    replacesDocumentId?: string | null,
  ) =>
    invoke<UploadResult>("upload_document_path", {
      path,
      sourceType,
      replacesDocumentId: replacesDocumentId ?? null,
    }),

  deleteDocument: (docId: string) =>
    invoke<void>("delete_document", { docId }),

  exportSourceDocument: (docId: string, destination: string) =>
    invoke<void>("export_source_document", { docId, destination }),

  updateAttribute: (fieldKey: string, value: string) =>
    invoke<ProfileAttribute>("update_attribute", { fieldKey, value }),

  confirmAttribute: (fieldKey: string) =>
    invoke<void>("confirm_attribute", { fieldKey }),

  resolveConflict: (conflictId: string, useCandidate: boolean) =>
    invoke<void>("resolve_conflict", { conflictId, useCandidate }),

  dismissConflict: (conflictId: string) =>
    invoke<void>("dismiss_conflict", { conflictId }),

  reparseAllDocuments: () => invoke<number>("reparse_all_documents"),

  saveWorkExperience: (input: WorkExperienceInput) =>
    invoke<WorkExperience>("save_work_experience", { input }),

  deleteWorkExperience: (id: string) =>
    invoke<void>("delete_work_experience", { id }),

  saveEducation: (input: EducationInput) =>
    invoke<Education>("save_education", { input }),

  deleteEducation: (id: string) =>
    invoke<void>("delete_education", { id }),

  saveSkill: (input: SkillInput) => invoke<SkillItem>("save_skill", { input }),

  deleteSkill: (id: string) => invoke<void>("delete_skill", { id }),

  setOnboardingCompleted: (completed: boolean) =>
    invoke<void>("set_onboarding_completed", { completed }),

  createBackup: (destination: string) =>
    invoke<BackupManifest>("create_backup", { destination }),

  restoreBackup: (archivePath: string) =>
    invoke<BackupManifest>("restore_backup", { archivePath }),

  exportProfileJson: (destination: string) =>
    invoke<void>("export_profile_json", { destination }),

  exportProfileMarkdown: (destination: string) =>
    invoke<void>("export_profile_markdown", { destination }),
};

export type SourcePickMode = "resume" | "professional_doc" | "linkedin_pdf";

export async function pickSourceFile(mode: SourcePickMode = "resume"): Promise<{
  path: string;
  sourceType: SourceType;
} | null> {
  const title =
    mode === "linkedin_pdf"
      ? "Select LinkedIn PDF Export"
      : mode === "professional_doc"
        ? "Select Executive Summary / Bio / Portfolio (PDF or DOCX)"
        : "Select Resume / CV (PDF or DOCX)";

  const selected = await open({
    multiple: false,
    title,
    filters:
      mode === "linkedin_pdf"
        ? [{ name: "LinkedIn PDF", extensions: ["pdf"] }]
        : [{ name: "Documents", extensions: ["pdf", "docx"] }],
  });

  if (!selected || Array.isArray(selected)) {
    return null;
  }

  const lower = selected.toLowerCase();
  const isDocx = lower.endsWith(".docx");
  const sourceType: SourceType =
    mode === "linkedin_pdf"
      ? "linkedin_pdf"
      : mode === "professional_doc"
        ? isDocx
          ? "professional_doc_docx"
          : "professional_doc_pdf"
        : isDocx
          ? "resume_docx"
          : "resume_pdf";

  return { path: selected, sourceType };
}

export async function pickSavePath(
  title: string,
  defaultPath: string,
  filterName: string,
  extensions: string[],
): Promise<string | null> {
  const selected = await save({
    title,
    defaultPath,
    filters: [{ name: filterName, extensions }],
  });
  return selected ?? null;
}

export async function pickBackupArchive(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    title: "Select Praxis Backup Archive (.zip)",
    filters: [{ name: "Praxis Backup", extensions: ["zip"] }],
  });
  if (!selected || Array.isArray(selected)) {
    return null;
  }
  return selected;
}
