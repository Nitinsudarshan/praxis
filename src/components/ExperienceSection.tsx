import { useState } from "react";
import { Pencil, Plus, Trash2 } from "lucide-react";
import type { WorkExperience, WorkExperienceInput } from "../types/praxis";
import { AttributionBadge } from "./AttributionBadge";

interface Props {
  experiences: WorkExperience[];
  busy: boolean;
  onSave: (input: WorkExperienceInput) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
}

const emptyForm = (): WorkExperienceInput => ({
  id: null,
  organization: "",
  designation: "",
  start_date: "",
  end_date: "",
  is_current: false,
  industry: "",
  responsibilities: [],
  achievements: [],
  projects: [],
});

export function ExperienceSection({
  experiences,
  busy,
  onSave,
  onDelete,
}: Props) {
  const [editing, setEditing] = useState<WorkExperienceInput | null>(null);
  const [respText, setRespText] = useState("");
  const [achText, setAchText] = useState("");
  const [projText, setProjText] = useState("");

  const startNew = () => {
    setEditing(emptyForm());
    setRespText("");
    setAchText("");
    setProjText("");
  };

  const startEdit = (exp: WorkExperience) => {
    setEditing({
      id: exp.id,
      organization: exp.organization,
      designation: exp.designation,
      start_date: exp.start_date ?? "",
      end_date: exp.end_date ?? "",
      is_current: exp.is_current,
      industry: exp.industry ?? "",
      responsibilities: exp.responsibilities,
      achievements: exp.achievements,
      projects: exp.projects,
    });
    setRespText(exp.responsibilities.join("\n"));
    setAchText(exp.achievements.join("\n"));
    setProjText(exp.projects.join("\n"));
  };

  const handleSubmit = async () => {
    if (!editing) return;
    const splitLines = (s: string) =>
      s
        .split("\n")
        .map((l) => l.trim())
        .filter(Boolean);
    await onSave({
      ...editing,
      start_date: editing.start_date?.trim() || null,
      end_date: editing.is_current ? null : editing.end_date?.trim() || null,
      industry: editing.industry?.trim() || null,
      responsibilities: splitLines(respText),
      achievements: splitLines(achText),
      projects: splitLines(projText),
    });
    setEditing(null);
  };

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Career History</h1>
          <p className="page-subtitle">
            Organizations, roles, responsibilities, achievements, and projects.
          </p>
        </div>
        <button className="btn btn-primary" onClick={startNew} disabled={busy}>
          <Plus size={15} />
          Add Role
        </button>
      </div>

      {editing && (
        <div className="card">
          <div className="card-header">
            <h2 className="card-title">
              {editing.id ? "Edit Experience" : "New Experience"}
            </h2>
          </div>
          <div className="grid-2">
            <div className="field-group">
              <label className="field-label">Designation / Role *</label>
              <input
                className="input"
                value={editing.designation}
                onChange={(e) =>
                  setEditing({ ...editing, designation: e.target.value })
                }
              />
            </div>
            <div className="field-group">
              <label className="field-label">Organization *</label>
              <input
                className="input"
                value={editing.organization}
                onChange={(e) =>
                  setEditing({ ...editing, organization: e.target.value })
                }
              />
            </div>
            <div className="field-group">
              <label className="field-label">Start Date</label>
              <input
                className="input"
                placeholder="e.g. Jan 2021"
                value={editing.start_date ?? ""}
                onChange={(e) =>
                  setEditing({ ...editing, start_date: e.target.value })
                }
              />
            </div>
            <div className="field-group">
              <label className="field-label">End Date</label>
              <input
                className="input"
                placeholder="e.g. Dec 2024"
                disabled={editing.is_current}
                value={editing.is_current ? "Present" : (editing.end_date ?? "")}
                onChange={(e) =>
                  setEditing({ ...editing, end_date: e.target.value })
                }
              />
            </div>
            <div className="field-group">
              <label className="field-label">Industry / Domain</label>
              <input
                className="input"
                placeholder="e.g. Financial Services, Software"
                value={editing.industry ?? ""}
                onChange={(e) =>
                  setEditing({ ...editing, industry: e.target.value })
                }
              />
            </div>
            <div className="field-group" style={{ justifyContent: "flex-end" }}>
              <label style={{ display: "flex", alignItems: "center", gap: 8 }}>
                <input
                  type="checkbox"
                  checked={editing.is_current}
                  onChange={(e) =>
                    setEditing({ ...editing, is_current: e.target.checked })
                  }
                />
                Current role
              </label>
            </div>
          </div>

          <div className="field-group">
            <label className="field-label">
              Responsibilities (one per line)
            </label>
            <textarea
              className="textarea"
              value={respText}
              onChange={(e) => setRespText(e.target.value)}
            />
          </div>
          <div className="field-group">
            <label className="field-label">Achievements (one per line)</label>
            <textarea
              className="textarea"
              value={achText}
              onChange={(e) => setAchText(e.target.value)}
            />
          </div>
          <div className="field-group">
            <label className="field-label">Projects (one per line)</label>
            <textarea
              className="textarea"
              value={projText}
              onChange={(e) => setProjText(e.target.value)}
            />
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

      {experiences.length === 0 ? (
        <div className="card empty-state">
          <h3>No career history yet</h3>
          <p>
            Upload a resume to extract your roles automatically, or add your
            experience manually.
          </p>
        </div>
      ) : (
        experiences.map((exp) => (
          <div className="card" key={exp.id}>
            <div className="card-header">
              <div>
                <h3 className="card-title">
                  {exp.designation} — {exp.organization}
                </h3>
                <div
                  style={{
                    fontSize: 12.5,
                    color: "var(--text-subtle)",
                    marginTop: 2,
                  }}
                >
                  {[
                    exp.start_date
                      ? `${exp.start_date} – ${exp.is_current ? "Present" : (exp.end_date ?? "")}`
                      : null,
                    exp.industry,
                  ]
                    .filter(Boolean)
                    .join(" · ")}
                </div>
              </div>
              <div className="btn-row">
                <AttributionBadge
                  kind={exp.attribution_kind}
                  confidence={exp.confidence}
                  needsReview={exp.needs_review}
                />
                <button
                  className="btn btn-sm"
                  onClick={() => startEdit(exp)}
                  disabled={busy}
                >
                  <Pencil size={13} />
                  Edit
                </button>
                <button
                  className="btn btn-sm btn-danger"
                  onClick={() => onDelete(exp.id)}
                  disabled={busy}
                >
                  <Trash2 size={13} />
                </button>
              </div>
            </div>

            {exp.responsibilities.length > 0 && (
              <>
                <div className="field-label">Responsibilities</div>
                <ul style={{ margin: "4px 0 10px", paddingLeft: 20 }}>
                  {exp.responsibilities.map((r, idx) => (
                    <li key={idx}>{r}</li>
                  ))}
                </ul>
              </>
            )}

            {exp.achievements.length > 0 && (
              <>
                <div className="field-label">Achievements</div>
                <ul style={{ margin: "4px 0 10px", paddingLeft: 20 }}>
                  {exp.achievements.map((a, idx) => (
                    <li key={idx}>{a}</li>
                  ))}
                </ul>
              </>
            )}

            {exp.projects.length > 0 && (
              <>
                <div className="field-label">Projects</div>
                <ul style={{ margin: "4px 0 0", paddingLeft: 20 }}>
                  {exp.projects.map((p, idx) => (
                    <li key={idx}>{p}</li>
                  ))}
                </ul>
              </>
            )}
          </div>
        ))
      )}
    </div>
  );
}
