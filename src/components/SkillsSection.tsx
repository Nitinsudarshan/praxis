import { useState } from "react";
import { Plus } from "lucide-react";
import type { SkillCategory, SkillInput, SkillItem } from "../types/praxis";

interface Props {
  skills: SkillItem[];
  busy: boolean;
  onSave: (input: SkillInput) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
}

const CATEGORIES: Array<{ key: SkillCategory; label: string }> = [
  { key: "technical", label: "Technical Skills" },
  { key: "tools", label: "Tools & Technologies" },
  { key: "functional", label: "Functional & Leadership Skills" },
  { key: "certification", label: "Certifications" },
];

export function SkillsSection({ skills, busy, onSave, onDelete }: Props) {
  const [name, setName] = useState("");
  const [category, setCategory] = useState<SkillCategory>("technical");

  const handleAdd = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim()) return;
    await onSave({ name: name.trim(), category });
    setName("");
  };

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Skills & Certifications</h1>
          <p className="page-subtitle">
            Technical skills, functional strengths, tools, and credentials.
          </p>
        </div>
      </div>

      <div className="card">
        <form onSubmit={handleAdd} style={{ display: "flex", gap: 10, flexWrap: "wrap" }}>
          <input
            className="input"
            style={{ flex: "1 1 220px" }}
            placeholder="Add a skill, tool, or certification..."
            value={name}
            onChange={(e) => setName(e.target.value)}
          />
          <select
            className="select"
            style={{ width: 220 }}
            value={category}
            onChange={(e) => setCategory(e.target.value as SkillCategory)}
          >
            {CATEGORIES.map((c) => (
              <option key={c.key} value={c.key}>
                {c.label}
              </option>
            ))}
          </select>
          <button
            className="btn btn-primary"
            type="submit"
            disabled={busy || !name.trim()}
          >
            <Plus size={15} />
            Add
          </button>
        </form>
      </div>

      {skills.length === 0 ? (
        <div className="card empty-state">
          <h3>No skills recorded yet</h3>
          <p>
            Upload a resume to extract your skills automatically, or add them
            above.
          </p>
        </div>
      ) : (
        CATEGORIES.map((cat) => {
          const items = skills.filter((s) => s.category === cat.key);
          if (items.length === 0) return null;
          return (
            <div className="card" key={cat.key}>
              <div className="card-header">
                <h2 className="card-title">{cat.label}</h2>
                <span className="badge badge-neutral">{items.length}</span>
              </div>
              <div className="chip-list">
                {items.map((skill) => (
                  <span className="chip" key={skill.id}>
                    <span>{skill.name}</span>
                    {skill.attribution_kind === "extracted_inferred" && (
                      <span
                        className="badge badge-inferred"
                        style={{ padding: "0 5px", fontSize: 10 }}
                      >
                        Inferred
                      </span>
                    )}
                    <button
                      type="button"
                      onClick={() => onDelete(skill.id)}
                      disabled={busy}
                      title="Remove skill"
                      aria-label={`Remove ${skill.name}`}
                    >
                      ×
                    </button>
                  </span>
                ))}
              </div>
            </div>
          );
        })
      )}
    </div>
  );
}
