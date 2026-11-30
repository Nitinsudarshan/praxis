import { FileUp, ShieldCheck, UserPlus } from "lucide-react";

interface Props {
  busy: boolean;
  onUploadResume: () => void;
  onUploadLinkedinPdf: () => void;
  onStartManually: () => void;
}

export function FirstLaunch({
  busy,
  onUploadResume,
  onUploadLinkedinPdf,
  onStartManually,
}: Props) {
  return (
    <div className="onboarding-wrap">
      <div className="onboarding-card">
        <p className="brand-title" style={{ fontSize: 24 }}>
          Praxis
        </p>
        <p className="page-subtitle" style={{ marginBottom: 22 }}>
          Your local-first professional profile workspace.
        </p>

        <h1 style={{ fontSize: 20, margin: "0 0 10px" }}>
          Introduce yourself with an existing document
        </h1>
        <p style={{ color: "var(--text-muted)", margin: "0 0 22px" }}>
          Start by uploading a PDF or DOCX resume — or a LinkedIn PDF export.
          Praxis extracts your experience, education, and skills locally on your
          device so you can review and refine one consolidated profile.
        </p>

        <div className="btn-row" style={{ marginBottom: 24 }}>
          <button
            className="btn btn-primary"
            onClick={onUploadResume}
            disabled={busy}
          >
            <FileUp size={16} />
            {busy ? "Extracting..." : "Upload Resume (PDF / DOCX)"}
          </button>
          <button
            className="btn"
            onClick={onUploadLinkedinPdf}
            disabled={busy}
          >
            <FileUp size={16} />
            Upload LinkedIn PDF
          </button>
          <button
            className="btn"
            onClick={onStartManually}
            disabled={busy}
          >
            <UserPlus size={16} />
            Start Manually
          </button>
        </div>

        <div
          style={{
            display: "flex",
            alignItems: "flex-start",
            gap: 10,
            padding: 12,
            borderRadius: 6,
            background: "var(--surface-subtle)",
            fontSize: 12.5,
            color: "var(--text-muted)",
          }}
        >
          <ShieldCheck size={18} style={{ flexShrink: 0, marginTop: 1 }} />
          <span>
            <strong>100% local & offline.</strong> Your resumes and profile are
            stored exclusively on this computer in SQLite and your OS app-data
            folder. Nothing leaves your device without your explicit export.
          </span>
        </div>
      </div>
    </div>
  );
}
