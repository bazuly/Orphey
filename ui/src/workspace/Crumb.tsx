export function Crumb({
  name,
  baseUrl,
  disabled,
  onBaseUrl,
  onCommit,
}: {
  name: string;
  baseUrl: string;
  disabled: boolean;
  onBaseUrl: (value: string) => void;
  onCommit: () => void;
}) {
  return (
    <div className="crumb">
      <span className="crumb-name">{name || "No collection"}</span>
      <label className="base-line">
        <span>baseUrl</span>
        <input
          placeholder="optional, e.g. https://api.example.com"
          value={baseUrl}
          disabled={disabled}
          onChange={(e) => onBaseUrl(e.target.value)}
          onBlur={onCommit}
          onKeyDown={(e) => {
            if (e.key === "Enter") e.currentTarget.blur();
          }}
        />
      </label>
    </div>
  );
}
