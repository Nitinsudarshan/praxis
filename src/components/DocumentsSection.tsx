import { useState } from "react";
import { Download, Eye, EyeOff, FileUp, RefreshCw, Trash2 } from "lucide-react";
import { formatBytes } from "../lib/completion";
import type { SourceDocument } from "../types/praxis";

interface Props {
  documents: SourceDocument[];
  busy: boolean;
  onUploadResume: () => void;
  onUploadProfessionalDoc: () => void;
  onUploadLinkedinPdf: () => void;
  onReparseAll: () => void;
  onReplaceDocument: (docId: string) => void;
  onExportDocument: (doc: SourceDocument) => void;
  onDeleteDocument: (docId: string) => void;
}

export function DocumentsSection({
  documents,
  busy,
  onUploadResume,
  onUploadProfessionalDoc,
  onUploadLinkedinPdf,
  onReparseAll,
  onReplaceDocument,
  onExportDocument,
  onDeleteDocument,
}: Props) {
  const [expandedId, setExpandedId] = useState<string | null>(null);

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Sources & Documents</h1>
          <p className="page-subtitle">
            Add resumes, executive summaries, bios, or LinkedIn PDF exports. All
            sources remain preserved locally and enrich one consolidated profile.
          </p>
        </div>
        <div className="btn-row">
          <button
            className="btn btn-primary"
            onClick={onUploadResume}
            disabled={busy}
          >
            <FileUp size={15} />
            Add Resume / CV
          </button>
          <button
            className="btn"
            onClick={onUploadProfessionalDoc}
            disabled={busy}
          >
            <FileUp size={15} />
            Add Executive Summary / Bio
          </button>
          <button
            className="btn"
            onClick={onUploadLinkedinPdf}
            disabled={busy}
          >
            <FileUp size={15} />
            Add LinkedIn PDF
          </button>
          {documents.length > 0 && (
            <button
              className="btn"
              onClick={onReparseAll}
              disabled={busy}
              title="Re-run local extraction on all preserved documents"
            >
              <RefreshCw size={15} />
              Re-parse All
            </button>
          )}
        </div>
      </div>

      {documents.length === 0 ? (
        <div className="card empty-state">
          <h3>No documents uploaded yet</h3>
          <p>
            Upload a PDF or DOCX resume (or a LinkedIn PDF export). You can
            upload multiple versions over time without creating duplicate
            profiles.
          </p>
        </div>
      ) : (
        documents.map((doc) => {
          const isOpen = expandedId === doc.id;
          return (
            <div className="card" key={doc.id}>
              <div className="card-header" style={{ marginBottom: 8 }}>
                <div>
                  <h3 className="card-title">{doc.original_filename}</h3>
                  <div style={{ fontSize: 12, color: "var(--text-subtle)" }}>
                    {doc.source_type.replace(/_/g, " ")} ·{" "}
                    {formatBytes(doc.file_size)} · Uploaded{" "}
                    {new Date(doc.uploaded_at).toLocaleString()}
                  </div>
                </div>
                <div className="btn-row">
                  <span
                    className={`badge ${doc.is_active ? "badge-confirmed" : "badge-neutral"}`}
                  >
                    {doc.is_active ? "Active" : "Replaced"}
                  </span>
                  <span className="badge badge-extracted">
                    {doc.parse_status.replace(/_/g, " ")}
                  </span>
                </div>
              </div>

              {doc.parse_notes && (
                <div className="banner banner-warn" style={{ marginBottom: 10 }}>
                  {doc.parse_notes}
                </div>
              )}

              <div className="btn-row">
                <button
                  className="btn btn-sm"
                  onClick={() => setExpandedId(isOpen ? null : doc.id)}
                >
                  {isOpen ? <EyeOff size={13} /> : <Eye size={13} />}
                  {isOpen ? "Hide Extracted Text" : "View Extracted Text"}
                </button>
                <button
                  className="btn btn-sm"
                  onClick={() => onReplaceDocument(doc.id)}
                  disabled={busy}
                >
                  <RefreshCw size={13} />
                  Replace
                </button>
                <button
                  className="btn btn-sm"
                  onClick={() => onExportDocument(doc)}
                  disabled={busy}
                >
                  <Download size={13} />
                  Export Original
                </button>
                <button
                  className="btn btn-sm btn-danger"
                  onClick={() => onDeleteDocument(doc.id)}
                  disabled={busy}
                >
                  <Trash2 size={13} />
                  Remove
                </button>
              </div>

              {isOpen && (
                <div className="raw-text-box">
                  {doc.raw_text || "(No raw text extracted from this file)"}
                </div>
              )}
            </div>
          );
        })
      )}
    </div>
  );
}
