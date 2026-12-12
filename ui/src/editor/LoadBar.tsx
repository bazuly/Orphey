export type ProfileKind = "fixed" | "ramp_up" | "spike" | "pike";

export function LoadBar({
  kind,
  disabled,
  concurrency,
  rampStart,
  rampSeconds,
  peakUp,
  peakHold,
  peakDown,
  spikeBase,
  spikeAt,
  spikeFor,
  total,
  onKind,
  onConcurrency,
  onRampStart,
  onRampSeconds,
  onPeakUp,
  onPeakHold,
  onPeakDown,
  onSpikeBase,
  onSpikeAt,
  onSpikeFor,
  onTotal,
}: {
  kind: ProfileKind;
  disabled: boolean;
  concurrency: number;
  rampStart: number;
  rampSeconds: number;
  peakUp: number;
  peakHold: number;
  peakDown: number;
  spikeBase: number;
  spikeAt: number;
  spikeFor: number;
  total: number;
  onKind: (kind: ProfileKind) => void;
  onConcurrency: (value: number) => void;
  onRampStart: (value: number) => void;
  onRampSeconds: (value: number) => void;
  onPeakUp: (value: number) => void;
  onPeakHold: (value: number) => void;
  onPeakDown: (value: number) => void;
  onSpikeBase: (value: number) => void;
  onSpikeAt: (value: number) => void;
  onSpikeFor: (value: number) => void;
  onTotal: (value: number) => void;
}) {
  return (
    <div className="loadbar">
      <span className="load-kicker">Load test</span>
      <select
        value={kind}
        disabled={disabled}
        onChange={(e) => onKind(e.target.value as ProfileKind)}
      >
        <option value="fixed">Fixed</option>
        <option value="ramp_up">Ramp up</option>
        <option value="spike">Spike</option>
        <option value="pike">Peak</option>
      </select>
      {(kind === "ramp_up" || kind === "pike") && (
        <label>
          <span>Start</span>
          <input
            type="number"
            min={1}
            max={50}
            value={rampStart}
            disabled={disabled}
            onChange={(e) => onRampStart(Number(e.target.value))}
          />
        </label>
      )}
      {kind === "spike" && (
        <label>
          <span>Base</span>
          <input
            type="number"
            min={1}
            max={50}
            value={spikeBase}
            disabled={disabled}
            onChange={(e) => onSpikeBase(Number(e.target.value))}
          />
        </label>
      )}
      <label>
        <span>{kind === "fixed" ? "Concurrent" : kind === "spike" ? "Spike" : "Max"}</span>
        <input
          type="number"
          min={1}
          max={50}
          value={concurrency}
          disabled={disabled}
          onChange={(e) => onConcurrency(Number(e.target.value))}
        />
      </label>
      {kind === "ramp_up" && (
        <label>
          <span>Ramp, s</span>
          <input
            type="number"
            min={1}
            max={60}
            value={rampSeconds}
            disabled={disabled}
            onChange={(e) => onRampSeconds(Number(e.target.value))}
          />
        </label>
      )}
      {kind === "pike" && (
        <>
          <label>
            <span>Up, s</span>
            <input
              type="number"
              min={1}
              max={60}
              value={peakUp}
              disabled={disabled}
              onChange={(e) => onPeakUp(Number(e.target.value))}
            />
          </label>
          <label>
            <span>Hold, s</span>
            <input
              type="number"
              min={0}
              max={60}
              value={peakHold}
              disabled={disabled}
              onChange={(e) => onPeakHold(Number(e.target.value))}
            />
          </label>
          <label>
            <span>Down, s</span>
            <input
              type="number"
              min={0}
              max={60}
              value={peakDown}
              disabled={disabled}
              onChange={(e) => onPeakDown(Number(e.target.value))}
            />
          </label>
        </>
      )}
      {kind === "spike" && (
        <>
          <label>
            <span>At, s</span>
            <input
              type="number"
              min={0}
              max={60}
              value={spikeAt}
              disabled={disabled}
              onChange={(e) => onSpikeAt(Number(e.target.value))}
            />
          </label>
          <label>
            <span>For, s</span>
            <input
              type="number"
              min={1}
              max={60}
              value={spikeFor}
              disabled={disabled}
              onChange={(e) => onSpikeFor(Number(e.target.value))}
            />
          </label>
        </>
      )}
      <label>
        <span>Requests</span>
        <input
          type="number"
          min={1}
          max={2000}
          value={total}
          disabled={disabled}
          onChange={(e) => onTotal(Number(e.target.value))}
        />
      </label>
    </div>
  );
}
