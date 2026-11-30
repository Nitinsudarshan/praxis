import { describe, expect, it } from "vitest";
import {
  calculateProfileCompletion,
  formatBytes,
  formatFieldLabel,
} from "./completion";
import type { ProfileSnapshot } from "../types/praxis";

const emptySnapshot: ProfileSnapshot = {
  attributes: [],
  experiences: [],
  educations: [],
  skills: [],
  documents: [],
  conflicts: [],
  extracted_facts_count: 0,
  settings: {
    data_dir: "/tmp/praxis",
    db_path: "/tmp/praxis/praxis.db",
    documents_dir: "/tmp/praxis/documents",
    log_path: "/tmp/praxis/logs/praxis.log",
    onboarding_completed: false,
    offline_mode_enforced: true,
  },
};

describe("calculateProfileCompletion", () => {
  it("returns 0% for an empty profile", () => {
    const res = calculateProfileCompletion(emptySnapshot);
    expect(res.percentage).toBe(0);
    expect(res.completedCount).toBe(0);
    expect(res.missingItems.length).toBe(8);
  });

  it("calculates partial completion accurately", () => {
    const partial: ProfileSnapshot = {
      ...emptySnapshot,
      attributes: [
        {
          field_key: "full_name",
          value: "Aarav Mehta",
          source_document_id: "doc-1",
          attribution_kind: "user_confirmed",
          confidence: 1,
          needs_review: false,
          created_at: "2026-11-30T00:00:00Z",
          updated_at: "2026-11-30T00:00:00Z",
        },
        {
          field_key: "email",
          value: "aarav@example.com",
          source_document_id: "doc-1",
          attribution_kind: "extracted_explicit",
          confidence: 0.96,
          needs_review: false,
          created_at: "2026-11-30T00:00:00Z",
          updated_at: "2026-11-30T00:00:00Z",
        },
      ],
      skills: [
        {
          id: "s-1",
          name: "Rust",
          category: "technical",
          source_document_id: "doc-1",
          attribution_kind: "extracted_explicit",
          confidence: 0.85,
          needs_review: false,
          created_at: "2026-11-30T00:00:00Z",
          updated_at: "2026-11-30T00:00:00Z",
        },
      ],
    };

    const res = calculateProfileCompletion(partial);
    expect(res.completedCount).toBe(3);
    expect(res.percentage).toBe(38);
    expect(res.missingItems).toContain("Career History");
    expect(res.missingItems).not.toContain("Full Name");
  });
});

describe("formatting helpers", () => {
  it("formats known field labels", () => {
    expect(formatFieldLabel("full_name")).toBe("Full Name");
    expect(formatFieldLabel("linkedin_url")).toBe("LinkedIn URL");
  });

  it("formats byte sizes", () => {
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(2048)).toBe("2.0 KB");
  });
});
