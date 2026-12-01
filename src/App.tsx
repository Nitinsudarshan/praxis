import { useCallback, useEffect, useState } from "react";
import {
  AlertTriangle,
  Archive,
  Briefcase,
  FileText,
  GraduationCap,
  Settings,
  ShieldCheck,
  Sparkles,
  User,
} from "lucide-react";
import {
  api,
  pickBackupArchive,
  pickSavePath,
  pickSourceFile,
  type SourcePickMode,
} from "./lib/api";
import type {
  EducationInput,
  ProfileSnapshot,
  SkillInput,
  SourceDocument,
  WorkExperienceInput,
} from "./types/praxis";
import { FirstLaunch } from "./components/FirstLaunch";
import { OverviewSection } from "./components/OverviewSection";
import { ExperienceSection } from "./components/ExperienceSection";
import { EducationSection } from "./components/EducationSection";
import { SkillsSection } from "./components/SkillsSection";
import { DocumentsSection } from "./components/DocumentsSection";
import { ConflictsSection } from "./components/ConflictsSection";
import { DataOwnershipSection } from "./components/DataOwnershipSection";
import { SettingsSection } from "./components/SettingsSection";

type NavTab =
  | "overview"
  | "experience"
  | "education"
  | "skills"
  | "documents"
  | "conflicts"
  | "backup"
  | "settings";

export function App() {
  const [snapshot, setSnapshot] = useState<ProfileSnapshot | null>(null);
  const [tab, setTab] = useState<NavTab>("overview");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const loadSnapshot = useCallback(async () => {
    try {
      const data = await api.getProfileSnapshot();
      setSnapshot(data);
    } catch (err) {
      setError(`Failed to load local profile: ${String(err)}`);
    }
  }, []);

  useEffect(() => {
    void loadSnapshot();
  }, [loadSnapshot]);

  const runAction = async (fn: () => Promise<string | void>) => {
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const msg = await fn();
      await loadSnapshot();
      if (msg) setNotice(msg);
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleUpload = (mode: SourcePickMode = "resume", replacesDocId?: string) =>
    runAction(async () => {
      const picked = await pickSourceFile(mode);
      if (!picked) return;
      const res = await api.uploadDocumentPath(
        picked.path,
        picked.sourceType,
        replacesDocId ?? null,
      );
      const conflictMsg =
        res.conflicts_detected > 0
          ? ` ${res.conflicts_detected} conflict(s) flagged for review.`
          : "";
      return `Imported "${res.document.original_filename}": extracted ${res.facts_extracted} fact(s), ${res.experiences_added} role(s), ${res.educations_added} education item(s), and ${res.skills_added} skill(s).${conflictMsg}`;
    });

  const handleReparseAll = () =>
    runAction(async () => {
      const count = await api.reparseAllDocuments();
      return `Re-parsed ${count} preserved source document(s). Confirmed profile fields were kept intact.`;
    });

  const handleStartManually = () =>
    runAction(async () => {
      await api.setOnboardingCompleted(true);
    });

  const handleExportDocument = (doc: SourceDocument) =>
    runAction(async () => {
      const ext = doc.original_filename.split(".").pop() || "pdf";
      const dest = await pickSavePath(
        "Export Original Document",
        doc.original_filename,
        "Document",
        [ext],
      );
      if (!dest) return;
      await api.exportSourceDocument(doc.id, dest);
      return `Exported "${doc.original_filename}" to ${dest}`;
    });

  const handleCreateBackup = () =>
    runAction(async () => {
      const dateStr = new Date().toISOString().slice(0, 10);
      const dest = await pickSavePath(
        "Save Praxis Backup Archive",
        `praxis-backup-${dateStr}.zip`,
        "Praxis Backup Archive",
        ["zip"],
      );
      if (!dest) return;
      const manifest = await api.createBackup(dest);
      return `Backup saved (${manifest.document_count} document(s)) to ${dest}`;
    });

  const handleRestoreBackup = () =>
    runAction(async () => {
      const archive = await pickBackupArchive();
      if (!archive) return;
      const manifest = await api.restoreBackup(archive);
      return `Restored Praxis backup (${manifest.document_count} document(s), created ${manifest.created_at}).`;
    });

  const handleExportJson = () =>
    runAction(async () => {
      const dest = await pickSavePath(
        "Export Complete Profile (JSON)",
        "praxis-profile.json",
        "JSON",
        ["json"],
      );
      if (!dest) return;
      await api.exportProfileJson(dest);
      return `Exported complete profile JSON to ${dest}`;
    });

  const handleExportMarkdown = () =>
    runAction(async () => {
      const dest = await pickSavePath(
        "Export Profile Summary (Markdown)",
        "praxis-profile.md",
        "Markdown",
        ["md"],
      );
      if (!dest) return;
      await api.exportProfileMarkdown(dest);
      return `Exported profile Markdown to ${dest}`;
    });

  if (!snapshot) {
    return (
      <div className="onboarding-wrap">
        <div className="card" style={{ maxWidth: 420, textAlign: "center" }}>
          <h2 className="card-title">Opening Praxis...</h2>
          {error && (
            <div className="banner banner-error" style={{ marginTop: 12 }}>
              {error}
            </div>
          )}
        </div>
      </div>
    );
  }

  if (!snapshot.settings.onboarding_completed) {
    return (
      <>
        {error && (
          <div className="banner banner-error" style={{ margin: 16 }}>
            {error}
          </div>
        )}
        <FirstLaunch
          busy={busy}
          onUploadResume={() => void handleUpload("resume")}
          onUploadLinkedinPdf={() => void handleUpload("linkedin_pdf")}
          onStartManually={() => void handleStartManually()}
        />
      </>
    );
  }

  const openConflictsCount = snapshot.conflicts.filter(
    (c) => c.status === "open",
  ).length;

  const navItems: Array<{
    id: NavTab;
    label: string;
    icon: React.ReactNode;
    count?: number;
    warn?: boolean;
  }> = [
    { id: "overview", label: "Overview", icon: <User size={16} /> },
    {
      id: "experience",
      label: "Career History",
      icon: <Briefcase size={16} />,
      count: snapshot.experiences.length,
    },
    {
      id: "education",
      label: "Education",
      icon: <GraduationCap size={16} />,
      count: snapshot.educations.length,
    },
    {
      id: "skills",
      label: "Skills",
      icon: <Sparkles size={16} />,
      count: snapshot.skills.length,
    },
    {
      id: "documents",
      label: "Sources",
      icon: <FileText size={16} />,
      count: snapshot.documents.length,
    },
    {
      id: "conflicts",
      label: "Review & Conflicts",
      icon: <AlertTriangle size={16} />,
      count: openConflictsCount || undefined,
      warn: openConflictsCount > 0,
    },
    { id: "backup", label: "Backup & Export", icon: <Archive size={16} /> },
    { id: "settings", label: "Settings", icon: <Settings size={16} /> },
  ];

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <p className="brand-title">Praxis</p>
          <p className="brand-subtitle">Professional Profile Workspace</p>
        </div>

        <nav className="nav-list" aria-label="Primary navigation">
          {navItems.map((item) => (
            <button
              key={item.id}
              className={`nav-item ${tab === item.id ? "active" : ""}`}
              onClick={() => setTab(item.id)}
            >
              <span className="nav-item-left">
                {item.icon}
                <span>{item.label}</span>
              </span>
              {item.count !== undefined && item.count > 0 && (
                <span className={`nav-pill ${item.warn ? "warn" : ""}`}>
                  {item.count}
                </span>
              )}
            </button>
          ))}
        </nav>

        <div className="sidebar-footer">
          <ShieldCheck size={14} />
          <span>Local-first · Offline ready</span>
        </div>
      </aside>

      <main className="main-content">
        {error && (
          <div className="banner banner-error">
            <span>{error}</span>
            <button className="btn btn-sm" onClick={() => setError(null)}>
              Dismiss
            </button>
          </div>
        )}
        {notice && (
          <div className="banner banner-success">
            <span>{notice}</span>
            <button className="btn btn-sm" onClick={() => setNotice(null)}>
              Dismiss
            </button>
          </div>
        )}

        {tab === "overview" && (
          <OverviewSection
            snapshot={snapshot}
            busy={busy}
            onUpdateAttribute={(k, v) =>
              runAction(async () => {
                await api.updateAttribute(k, v);
                return "Saved and confirmed.";
              })
            }
            onConfirmAttribute={(k) =>
              runAction(async () => {
                await api.confirmAttribute(k);
                return "Confirmed extracted value.";
              })
            }
            onUploadResume={() => setTab("documents")}
            onOpenConflicts={() => setTab("conflicts")}
          />
        )}

        {tab === "experience" && (
          <ExperienceSection
            experiences={snapshot.experiences}
            busy={busy}
            onSave={(input: WorkExperienceInput) =>
              runAction(async () => {
                await api.saveWorkExperience(input);
                return "Experience saved.";
              })
            }
            onDelete={(id) =>
              runAction(async () => {
                await api.deleteWorkExperience(id);
                return "Experience removed.";
              })
            }
          />
        )}

        {tab === "education" && (
          <EducationSection
            educations={snapshot.educations}
            busy={busy}
            onSave={(input: EducationInput) =>
              runAction(async () => {
                await api.saveEducation(input);
                return "Education saved.";
              })
            }
            onDelete={(id) =>
              runAction(async () => {
                await api.deleteEducation(id);
                return "Education removed.";
              })
            }
          />
        )}

        {tab === "skills" && (
          <SkillsSection
            skills={snapshot.skills}
            busy={busy}
            onSave={(input: SkillInput) =>
              runAction(async () => {
                await api.saveSkill(input);
              })
            }
            onDelete={(id) =>
              runAction(async () => {
                await api.deleteSkill(id);
              })
            }
          />
        )}

        {tab === "documents" && (
          <DocumentsSection
            documents={snapshot.documents}
            busy={busy}
            onUploadResume={() => void handleUpload("resume")}
            onUploadProfessionalDoc={() => void handleUpload("professional_doc")}
            onUploadLinkedinPdf={() => void handleUpload("linkedin_pdf")}
            onReparseAll={() => void handleReparseAll()}
            onReplaceDocument={(docId) => void handleUpload("resume", docId)}
            onExportDocument={(doc) => void handleExportDocument(doc)}
            onDeleteDocument={(docId) =>
              void runAction(async () => {
                await api.deleteDocument(docId);
                return "Document removed. Your confirmed profile fields were kept.";
              })
            }
          />
        )}

        {tab === "conflicts" && (
          <ConflictsSection
            conflicts={snapshot.conflicts}
            documents={snapshot.documents}
            busy={busy}
            onResolve={(id, useCandidate) =>
              runAction(async () => {
                await api.resolveConflict(id, useCandidate);
                return "Conflict resolved and confirmed.";
              })
            }
            onDismiss={(id) =>
              runAction(async () => {
                await api.dismissConflict(id);
                return "Conflict dismissed.";
              })
            }
          />
        )}

        {tab === "backup" && (
          <DataOwnershipSection
            busy={busy}
            documentCount={snapshot.documents.length}
            onCreateBackup={() => void handleCreateBackup()}
            onRestoreBackup={() => void handleRestoreBackup()}
            onExportJson={() => void handleExportJson()}
            onExportMarkdown={() => void handleExportMarkdown()}
          />
        )}

        {tab === "settings" && <SettingsSection settings={snapshot.settings} />}
      </main>
    </div>
  );
}

export default App;
