import { HardDrive, ShieldCheck } from "lucide-react";
import type { AppSettings } from "../types/praxis";

interface Props {
  settings: AppSettings;
}

export function SettingsSection({ settings }: Props) {
  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Settings & Storage</h1>
          <p className="page-subtitle">
            Local storage paths and offline privacy configuration.
          </p>
        </div>
      </div>

      <div className="card">
        <div className="card-header">
          <h2 className="card-title">Privacy & Offline Mode</h2>
          <span className="badge badge-confirmed">
            <ShieldCheck size={12} /> Local-Only Active
          </span>
        </div>
        <p style={{ color: "var(--text-muted)", margin: 0 }}>
          Praxis Phase 1 operates 100% locally without an internet connection,
          external AI APIs, or user accounts. Application logs record operational
          events only and never store personal information or document text.
        </p>
      </div>

      <div className="card">
        <div className="card-header">
          <h2 className="card-title">Local Data Paths (OS-Managed)</h2>
          <HardDrive size={16} color="var(--text-subtle)" />
        </div>

        <div className="field-group">
          <div className="field-label">Application Data Directory</div>
          <div className="mono">{settings.data_dir}</div>
        </div>

        <div className="field-group">
          <div className="field-label">SQLite Database</div>
          <div className="mono">{settings.db_path}</div>
        </div>

        <div className="field-group">
          <div className="field-label">Original Documents Vault</div>
          <div className="mono">{settings.documents_dir}</div>
        </div>

        <div className="field-group" style={{ marginBottom: 0 }}>
          <div className="field-label">Operational Log File (PII-Free)</div>
          <div className="mono">{settings.log_path}</div>
        </div>
      </div>
    </div>
  );
}
