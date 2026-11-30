import type { ProfileAttribute, ProfileSnapshot } from "../types/praxis";

export interface CompletionSummary {
  percentage: number;
  completedCount: number;
  totalCount: number;
  missingItems: string[];
}

export function getAttributeMap(
  attributes: ProfileAttribute[],
): Record<string, ProfileAttribute> {
  const map: Record<string, ProfileAttribute> = {};
  for (const attr of attributes) {
    map[attr.field_key] = attr;
  }
  return map;
}

export function calculateProfileCompletion(
  snapshot: ProfileSnapshot,
): CompletionSummary {
  const attrs = getAttributeMap(snapshot.attributes);
  const checks: Array<{ label: string; ok: boolean }> = [
    { label: "Full Name", ok: Boolean(attrs.full_name?.value.trim()) },
    { label: "Email Address", ok: Boolean(attrs.email?.value.trim()) },
    { label: "Phone or Location", ok: Boolean(attrs.phone?.value.trim() || attrs.location?.value.trim()) },
    { label: "Headline or Summary", ok: Boolean(attrs.headline?.value.trim() || attrs.summary?.value.trim()) },
    { label: "Career History", ok: snapshot.experiences.length > 0 },
    { label: "Education", ok: snapshot.educations.length > 0 },
    { label: "Skills", ok: snapshot.skills.length > 0 },
    { label: "Source Document", ok: snapshot.documents.length > 0 },
  ];

  const completedCount = checks.filter((c) => c.ok).length;
  const totalCount = checks.length;
  const percentage = Math.round((completedCount / totalCount) * 100);
  const missingItems = checks.filter((c) => !c.ok).map((c) => c.label);

  return { percentage, completedCount, totalCount, missingItems };
}

export function formatFieldLabel(key: string): string {
  switch (key) {
    case "full_name":
      return "Full Name";
    case "email":
      return "Email";
    case "phone":
      return "Phone";
    case "location":
      return "Location";
    case "headline":
      return "Headline";
    case "summary":
      return "Professional Summary";
    case "linkedin_url":
      return "LinkedIn URL";
    default:
      return key.replace(/_/g, " ");
  }
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}
