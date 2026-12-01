import { CheckCircle2 } from "lucide-react";
import { formatFieldLabel } from "../lib/completion";
import type { ProfileConflict, SourceDocument } from "../types/praxis";

interface Props {
  conflicts: ProfileConflict[];
  documents: SourceDocument[];
  busy: boolean;
  onResolve: (conflictId: string, useCandidate: boolean) => Promise<void>;
  onDismiss: (conflictId: string) => Promise<void>;
}

export function ConflictsSection({
  conflicts,
  documents,
  busy,
  onResolve,
  onDismiss,
}: Props) {
  const docName = (id: string | null) =>
    documents.find((d) => d.id === id)?.original_filename ?? "Manual / Prior Source";

  const openConflicts = conflicts.filter((c) => c.status === "open");
  const resolvedConflicts = conflicts.filter((c) => c.status !== "open");

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Review & Conflicts</h1>
          <p className="page-subtitle">
            When multiple documents disagree, Praxis preserves both source
            values until you choose which one belongs on your consolidated
            profile.
          </p>
        </div>
      </div>

      {openConflicts.length === 0 ? (
        <div className="card empty-state">
          <CheckCircle2
            size={28}
            style={{ color: "var(--success)", marginBottom: 8 }}
          />
          <h3>No open conflicts</h3>
          <p>
            All extracted values across your uploaded documents are consistent
            or have been resolved.
          </p>
        </div>
      ) : (
        openConflicts.map((conflict) => (
          <div className="card" key={conflict.id}>
            <div className="card-header">
              <h2 className="card-title">
                Conflict in {formatFieldLabel(conflict.field_key)}
              </h2>
              <span className="badge badge-inferred">Needs Decision</span>
            </div>
            <div className="grid-2" style={{ marginBottom: 14 }}>
              <div
                style={{
                  padding: 12,
                  borderRadius: 6,
                  border: "1px solid var(--border)",
                  background: "var(--surface-subtle)",
                }}
              >
                <div className="field-label">Current Profile Value</div>
                <div style={{ fontWeight: 600, margin: "4px 0" }}>
                  {conflict.existing_value}
                </div>
                <div style={{ fontSize: 12, color: "var(--text-subtle)" }}>
                  Source: {docName(conflict.existing_source_document_id)}
                </div>
              </div>

              <div
                style={{
                  padding: 12,
                  borderRadius: 6,
                  border: "1px solid var(--border)",
                  background: "var(--surface-subtle)",
                }}
              >
                <div className="field-label">New Document Value</div>
                <div style={{ fontWeight: 600, margin: "4px 0" }}>
                  {conflict.candidate_value}
                </div>
                <div style={{ fontSize: 12, color: "var(--text-subtle)" }}>
                  Source: {docName(conflict.candidate_source_document_id)} ·{" "}
                  {Math.round(conflict.candidate_confidence * 100)}% confidence
                </div>
              </div>
            </div>

            <div className="btn-row">
              <button
                className="btn"
                disabled={busy}
                onClick={() => onResolve(conflict.id, false)}
              >
                Keep Current Value
              </button>
              <button
                className="btn btn-primary"
                disabled={busy}
                onClick={() => onResolve(conflict.id, true)}
              >
                Use New Value
              </button>
              <button
                className="btn btn-danger"
                disabled={busy}
                onClick={() => onDismiss(conflict.id)}
              >
                Dismiss (Neither)
              </button>
            </div>
          </div>
        ))
      )}

      {resolvedConflicts.length > 0 && (
        <div className="card">
          <div className="card-header">
            <h2 className="card-title">Resolved History</h2>
            <span className="badge badge-neutral">
              {resolvedConflicts.length}
            </span>
          </div>
          {resolvedConflicts.map((c) => (
            <div
              key={c.id}
              style={{
                padding: "8px 0",
                borderTop: "1px solid var(--border)",
                fontSize: 13,
              }}
            >
              <strong>{formatFieldLabel(c.field_key)}</strong>:{" "}
              {c.status === "resolved_use_candidate"
                ? `Updated to "${c.candidate_value}" (was "${c.existing_value}")`
                : c.status === "dismissed"
                  ? `Dismissed conflict ("${c.existing_value}" vs "${c.candidate_value}")`
                  : `Kept "${c.existing_value}" (ignored "${c.candidate_value}")`}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
