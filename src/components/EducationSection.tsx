import { useState } from "react";
import { Pencil, Plus, Trash2 } from "lucide-react";
import type { Education, EducationInput } from "../types/praxis";
import { AttributionBadge } from "./AttributionBadge";

interface Props {
  educations: Education[];
  busy: boolean;
  onSave: (input: EducationInput) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
}

const emptyEdu = (): EducationInput => ({
  id: null,
  institution: "",
  qualification: "",
  field_of_study: "",
  start_date: "",
  end_date: "",
});

export function EducationSection({ educations, busy, onSave, onDelete }: Props) {
  const [editing, setEditing] = useState<EducationInput | null>(null);

  const handleSubmit = async () => {
    if (!editing) return;
    await onSave({
      ...editing,
      field_of_study: editing.field_of_study?.trim() || null,
      start_date: editing.start_date?.trim() || null,
      end_date: editing.end_date?.trim() || null,
    });
    setEditing(null);
  };

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Education</h1>
          <p className="page-subtitle">
            Academic qualifications, degrees, and institutions.
          </p>
        </div>
        <button
          className="btn btn-primary"
          onClick={() => setEditing(emptyEdu())}
          disabled={busy}
        >
          <Plus size={15} />
          Add Education
        </button>
      </div>

      {editing && (
        <div className="card">
          <div className="card-header">
            <h2 className="card-title">
              {editing.id ? "Edit Education" : "New Education"}
            </h2>
          </div>
          <div className="grid-2">
            <div className="field-group">
              <label className="field-label">Institution *</label>
              <input
                className="input"
                value={editing.institution}
                onChange={(e) =>
                  setEditing({ ...editing, institution: e.target.value })
                }
              />
            </div>
            <div className="field-group">
              <label className="field-label">Qualification / Degree *</label>
              <input
                className="input"
                value={editing.qualification}
                onChange={(e) =>
                  setEditing({ ...editing, qualification: e.target.value })
                }
              />
            </div>
            <div className="field-group">
              <label className="field-label">Field of Study</label>
              <input
                className="input"
                value={editing.field_of_study ?? ""}
                onChange={(e) =>
                  setEditing({ ...editing, field_of_study: e.target.value })
                }
              />
            </div>
            <div className="grid-2">
              <div className="field-group">
                <label className="field-label">Start Year</label>
                <input
                  className="input"
                  value={editing.start_date ?? ""}
                  onChange={(e) =>
                    setEditing({ ...editing, start_date: e.target.value })
                  }
                />
              </div>
              <div className="field-group">
                <label className="field-label">End Year</label>
                <input
                  className="input"
                  value={editing.end_date ?? ""}
                  onChange={(e) =>
                    setEditing({ ...editing, end_date: e.target.value })
                  }
                />
              </div>
            </div>
          </div>
          <div className="btn-row">
            <button
              className="btn btn-primary"
              onClick={handleSubmit}
              disabled={busy}
            >
              Save & Confirm
            </button>
            <button className="btn" onClick={() => setEditing(null)}>
              Cancel
            </button>
          </div>
        </div>
      )}

      {educations.length === 0 ? (
        <div className="card empty-state">
          <h3>No education records yet</h3>
          <p>Upload a resume or add your academic qualifications manually.</p>
        </div>
      ) : (
        educations.map((edu) => (
          <div className="card" key={edu.id}>
            <div className="card-header" style={{ marginBottom: 0 }}>
              <div>
                <h3 className="card-title">
                  {edu.qualification}
                  {edu.field_of_study ? ` in ${edu.field_of_study}` : ""}
                </h3>
                <div style={{ fontSize: 13, color: "var(--text-muted)" }}>
                  {edu.institution}
                  {edu.start_date || edu.end_date
                    ? ` · ${[edu.start_date, edu.end_date].filter(Boolean).join(" – ")}`
                    : ""}
                </div>
              </div>
              <div className="btn-row">
                <AttributionBadge
                  kind={edu.attribution_kind}
                  confidence={edu.confidence}
                  needsReview={edu.needs_review}
                />
                <button
                  className="btn btn-sm"
                  onClick={() =>
                    setEditing({
                      id: edu.id,
                      institution: edu.institution,
                      qualification: edu.qualification,
                      field_of_study: edu.field_of_study ?? "",
                      start_date: edu.start_date ?? "",
                      end_date: edu.end_date ?? "",
                    })
                  }
                  disabled={busy}
                >
                  <Pencil size={13} />
                  Edit
                </button>
                <button
                  className="btn btn-sm btn-danger"
                  onClick={() => onDelete(edu.id)}
                  disabled={busy}
                >
                  <Trash2 size={13} />
                </button>
              </div>
            </div>
          </div>
        ))
      )}
    </div>
  );
}
