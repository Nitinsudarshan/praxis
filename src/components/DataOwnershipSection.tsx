import { Archive, Download, FileJson, FileText, RotateCcw } from "lucide-react";

interface Props {
  busy: boolean;
  documentCount: number;
  onCreateBackup: () => void;
  onRestoreBackup: () => void;
  onExportJson: () => void;
  onExportMarkdown: () => void;
}

export function DataOwnershipSection({
  busy,
  documentCount,
  onCreateBackup,
  onRestoreBackup,
  onExportJson,
  onExportMarkdown,
}: Props) {
  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Backup & Export</h1>
          <p className="page-subtitle">
            You own your data completely. Back up your local database and
            original documents, restore on any machine, or export your profile.
          </p>
        </div>
      </div>

      <div className="grid-2">
        <div className="card">
          <div className="card-header">
            <h2 className="card-title">Full Local Backup (.zip)</h2>
          </div>
          <p style={{ color: "var(--text-muted)", marginTop: 0 }}>
            Packages a clean SQLite snapshot, all {documentCount} preserved
            original document(s), and a versioned manifest into a single portable
            archive.
          </p>
          <div className="btn-row">
            <button
              className="btn btn-primary"
              onClick={onCreateBackup}
              disabled={busy}
            >
              <Archive size={15} />
              Create Backup
            </button>
            <button
              className="btn"
              onClick={onRestoreBackup}
              disabled={busy}
            >
              <RotateCcw size={15} />
              Restore Backup
            </button>
          </div>
        </div>

        <div className="card">
          <div className="card-header">
            <h2 className="card-title">Profile Export</h2>
          </div>
          <p style={{ color: "var(--text-muted)", marginTop: 0 }}>
            Export your consolidated professional profile, source attributions,
            and structured history in open, portable formats.
          </p>
          <div className="btn-row">
            <button className="btn" onClick={onExportJson} disabled={busy}>
              <FileJson size={15} />
              Export JSON
            </button>
            <button className="btn" onClick={onExportMarkdown} disabled={busy}>
              <FileText size={15} />
              Export Markdown
            </button>
          </div>
        </div>
      </div>

      <div className="card">
        <div className="card-header">
          <h2 className="card-title">Document Export</h2>
        </div>
        <p style={{ color: "var(--text-muted)", margin: 0 }}>
          To export any individual original PDF or DOCX file, open the{" "}
          <strong>Source Documents</strong> tab and click{" "}
          <span style={{ display: "inline-flex", alignItems: "center", gap: 3 }}>
            <Download size={13} /> <strong>Export Original</strong>
          </span>
          .
        </p>
      </div>
    </div>
  );
}
