import { METHODS } from "../lib/draft";
import type { HttpMethod, RequestDraft } from "../types";
import { LoadBar, type ProfileKind } from "./LoadBar";

export function RequestBar({
  draft,
  enabled,
  showBase,
  sending,
  loading,
  status,
  profileKind,
  concurrency,
  rampStart,
  rampSeconds,
  peakUp,
  peakHold,
  peakDown,
  spikeBase,
  spikeAt,
  spikeFor,
  loadTotal,
  onMethod,
  onUrl,
  onSend,
  onRun,
  onStop,
  onProfileKind,
  onConcurrency,
  onRampStart,
  onRampSeconds,
  onPeakUp,
  onPeakHold,
  onPeakDown,
  onSpikeBase,
  onSpikeAt,
  onSpikeFor,
  onLoadTotal,
}: {
  draft: RequestDraft;
  enabled: boolean;
  showBase: boolean;
  sending: boolean;
  loading: boolean;
  status: string;
  profileKind: ProfileKind;
  concurrency: number;
  rampStart: number;
  rampSeconds: number;
  peakUp: number;
  peakHold: number;
  peakDown: number;
  spikeBase: number;
  spikeAt: number;
  spikeFor: number;
  loadTotal: number;
  onMethod: (method: HttpMethod) => void;
  onUrl: (url: string) => void;
  onSend: () => void;
  onRun: () => void;
  onStop: () => void;
  onProfileKind: (kind: ProfileKind) => void;
  onConcurrency: (value: number) => void;
  onRampStart: (value: number) => void;
  onRampSeconds: (value: number) => void;
  onPeakUp: (value: number) => void;
  onPeakHold: (value: number) => void;
  onPeakDown: (value: number) => void;
  onSpikeBase: (value: number) => void;
  onSpikeAt: (value: number) => void;
  onSpikeFor: (value: number) => void;
  onLoadTotal: (value: number) => void;
}) {
  return (
    <div className="request-bar">
      <div className="urlbar">
        <select
          className={`method-select method-${draft.method}`}
          value={draft.method}
          disabled={!enabled}
          onChange={(e) => onMethod(e.target.value as HttpMethod)}
        >
          {METHODS.map((method) => (
            <option key={method} value={method}>
              {method.toUpperCase()}
            </option>
          ))}
        </select>
        {showBase && <span className="base-chip">{`{{baseUrl}}`}</span>}
        <input
          className="url-input"
          placeholder="/path"
          value={draft.url}
          disabled={!enabled}
          onChange={(e) => onUrl(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") onSend();
          }}
        />
        <button
          type="button"
          className="load-run"
          disabled={!enabled || (sending && !loading)}
          onClick={() => {
            if (loading) {
              onStop();
              return;
            }
            onRun();
          }}
        >
          {loading ? "Stop" : "Run"}
        </button>
        <button type="button" className={sending ? "send busy" : "send"} disabled={!enabled} onClick={onSend}>
          {sending ? "Sending" : "Send"}
        </button>
      </div>
      <LoadBar
        kind={profileKind}
        disabled={!enabled || loading}
        concurrency={concurrency}
        rampStart={rampStart}
        rampSeconds={rampSeconds}
        peakUp={peakUp}
        peakHold={peakHold}
        peakDown={peakDown}
        spikeBase={spikeBase}
        spikeAt={spikeAt}
        spikeFor={spikeFor}
        total={loadTotal}
        onKind={onProfileKind}
        onConcurrency={onConcurrency}
        onRampStart={onRampStart}
        onRampSeconds={onRampSeconds}
        onPeakUp={onPeakUp}
        onPeakHold={onPeakHold}
        onPeakDown={onPeakDown}
        onSpikeBase={onSpikeBase}
        onSpikeAt={onSpikeAt}
        onSpikeFor={onSpikeFor}
        onTotal={onLoadTotal}
      />
      {status && <div className="status-note">{status}</div>}
    </div>
  );
}
