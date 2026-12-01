import { useEffect, useState } from "react";
import { Check, FileUp, Save } from "lucide-react";
import {
  calculateProfileCompletion,
  formatFieldLabel,
  getAttributeMap,
} from "../lib/completion";
import type { ProfileSnapshot } from "../types/praxis";
import { AttributionBadge } from "./AttributionBadge";

interface Props {
  snapshot: ProfileSnapshot;
  busy: boolean;
  onUpdateAttribute: (fieldKey: string, value: string) => Promise<void>;
  onConfirmAttribute: (fieldKey: string) => Promise<void>;
  onUploadResume: () => void;
  onOpenConflicts: () => void;
}

const PERSONAL_FIELDS = [
  { key: "full_name", placeholder: "Your full name" },
  { key: "headline", placeholder: "e.g. Principal Product Engineer" },
  { key: "email", placeholder: "name@example.com" },
  { key: "phone", placeholder: "+1 555-0100" },
  { key: "location", placeholder: "City, Country / Remote" },
  { key: "linkedin_url", placeholder: "https://linkedin.com/in/your-handle" },
];

export function OverviewSection({
  snapshot,
  busy,
  onUpdateAttribute,
  onConfirmAttribute,
  onUploadResume,
  onOpenConflicts,
}: Props) {
  const attrMap = getAttributeMap(snapshot.attributes);
  const completion = calculateProfileCompletion(snapshot);
  const openConflicts = snapshot.conflicts.filter((c) => c.status === "open");

  const [drafts, setDrafts] = useState<Record<string, string>>({});

  useEffect(() => {
    const next: Record<string, string> = {};
    for (const f of [...PERSONAL_FIELDS, { key: "summary", placeholder: "" }]) {
      next[f.key] = attrMap[f.key]?.value ?? "";
    }
    setDrafts(next);
  }, [snapshot.attributes]);

  const docNameById = (id: string | null) =>
    snapshot.documents.find((d) => d.id === id)?.original_filename;

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">
            {attrMap.full_name?.value || "Professional Profile"}
          </h1>
          <p className="page-subtitle">
            {attrMap.headline?.value ||
              "Consolidated local identity built from your documents and edits."}
          </p>
        </div>
        <button
          className="btn btn-primary"
          onClick={onUploadResume}
          disabled={busy}
        >
          <FileUp size={15} />
          Add Source
        </button>
      </div>

      {openConflicts.length > 0 && (
        <div className="banner banner-warn">
          <span>
            <strong>{openConflicts.length} conflicting value(s)</strong>{" "}
            detected across your uploaded documents. Nothing was overwritten.
          </span>
          <button className="btn btn-sm" onClick={onOpenConflicts}>
            Review Conflicts
          </button>
        </div>
      )}

      <div className="card">
        <div className="card-header">
          <h2 className="card-title">Profile Completion</h2>
          <strong>
            {completion.percentage}% ({completion.completedCount}/
            {completion.totalCount})
          </strong>
        </div>
        <div className="progress-bar">
          <div
            className="progress-fill"
            style={{ width: `${completion.percentage}%` }}
          />
        </div>
        {completion.missingItems.length > 0 ? (
          <p style={{ margin: "6px 0 0", fontSize: 12.5, color: "var(--text-muted)" }}>
            Missing: {completion.missingItems.join(", ")}
          </p>
        ) : (
          <p style={{ margin: "6px 0 0", fontSize: 12.5, color: "var(--success)" }}>
            All core Phase 1 profile sections are populated.
          </p>
        )}
      </div>

      <div className="card">
        <div className="card-header">
          <h2 className="card-title">Personal Information & Links</h2>
          <span style={{ fontSize: 12, color: "var(--text-subtle)" }}>
            {snapshot.documents.length} source document(s) ·{" "}
            {snapshot.extracted_facts_count} extracted fact(s)
          </span>
        </div>

        <div className="grid-2">
          {PERSONAL_FIELDS.map(({ key, placeholder }) => {
            const attr = attrMap[key];
            const draft = drafts[key] ?? "";
            const isDirty = draft.trim() !== (attr?.value ?? "").trim();

            return (
              <div className="field-group" key={key}>
                <div className="field-label-row">
                  <label className="field-label" htmlFor={`field-${key}`}>
                    {formatFieldLabel(key)}
                  </label>
                  {attr && (
                    <AttributionBadge
                      kind={attr.attribution_kind}
                      confidence={attr.confidence}
                      needsReview={attr.needs_review}
                      sourceName={docNameById(attr.source_document_id)}
                    />
                  )}
                </div>
                <div style={{ display: "flex", gap: 6 }}>
                  <input
                    id={`field-${key}`}
                    className="input"
                    value={draft}
                    placeholder={placeholder}
                    onChange={(e) =>
                      setDrafts((prev) => ({ ...prev, [key]: e.target.value }))
                    }
                  />
                  {isDirty && (
                    <button
                      className="btn btn-primary btn-sm"
                      disabled={busy}
                      onClick={() => onUpdateAttribute(key, draft)}
                      title="Save and confirm"
                    >
                      <Save size={13} />
                    </button>
                  )}
                  {!isDirty &&
                    attr &&
                    attr.attribution_kind !== "user_confirmed" && (
                      <button
                        className="btn btn-sm"
                        disabled={busy}
                        onClick={() => onConfirmAttribute(key)}
                        title="Confirm extracted value"
                      >
                        <Check size={13} />
                      </button>
                    )}
                </div>
              </div>
            );
          })}
        </div>

        <div className="field-group" style={{ marginTop: 8 }}>
          <div className="field-label-row">
            <label className="field-label" htmlFor="field-summary">
              Professional Summary
            </label>
            {attrMap.summary && (
              <AttributionBadge
                kind={attrMap.summary.attribution_kind}
                confidence={attrMap.summary.confidence}
                needsReview={attrMap.summary.needs_review}
                sourceName={docNameById(attrMap.summary.source_document_id)}
              />
            )}
          </div>
          <textarea
            id="field-summary"
            className="textarea"
            value={drafts.summary ?? ""}
            placeholder="A concise overview of your background, domain expertise, and direction..."
            onChange={(e) =>
              setDrafts((prev) => ({ ...prev, summary: e.target.value }))
            }
          />
          <div className="btn-row" style={{ marginTop: 6 }}>
            <button
              className="btn btn-primary btn-sm"
              disabled={
                busy ||
                (drafts.summary ?? "").trim() ===
                  (attrMap.summary?.value ?? "").trim()
              }
              onClick={() => onUpdateAttribute("summary", drafts.summary ?? "")}
            >
              <Save size={13} />
              Save Summary
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
