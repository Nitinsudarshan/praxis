import type { AttributionKind } from "../types/praxis";

interface Props {
  kind: AttributionKind;
  confidence: number;
  needsReview?: boolean;
  sourceName?: string;
}

export function AttributionBadge({
  kind,
  confidence,
  needsReview,
  sourceName,
}: Props) {
  const pct = Math.round(confidence * 100);
  const title = sourceName ? `Source: ${sourceName}` : undefined;

  if (kind === "user_confirmed") {
    return (
      <span className="badge badge-confirmed" title={title}>
        Confirmed
      </span>
    );
  }

  if (kind === "extracted_inferred") {
    return (
      <span className="badge badge-inferred" title={title}>
        Inferred · {pct}%{needsReview ? " · Review" : ""}
      </span>
    );
  }

  return (
    <span className="badge badge-extracted" title={title}>
      Extracted · {pct}%{needsReview ? " · Review" : ""}
    </span>
  );
}
