export type Pair = [string, string];

export function KvTable({
  rows,
  onChange,
  keyList,
  valueList,
}: {
  rows: Pair[];
  onChange: (rows: Pair[]) => void;
  keyList?: string;
  valueList?: string;
}) {
  const edit = (index: number, column: 0 | 1, text: string) => {
    const next = rows.map((row): Pair => [row[0], row[1]]);
    if (index === rows.length) next.push(["", ""]);
    next[index][column] = text;
    onChange(next);
  };

  return (
    <div className="kv-table">
      <div className="kv-row kv-head">
        <span>Key</span>
        <span>Value</span>
        <span />
      </div>
      {[...rows, ["", ""] as Pair].map(([key, value], index) => {
        const isNew = index === rows.length;
        return (
          <div className={`kv-row ${isNew ? "kv-new" : ""}`} key={index}>
            <input
              placeholder={isNew ? "Add key" : "Key"}
              value={key}
              list={keyList}
              spellCheck={false}
              onChange={(e) => edit(index, 0, e.target.value)}
            />
            <input
              placeholder={isNew ? "Value" : ""}
              value={value}
              list={valueList}
              spellCheck={false}
              onChange={(e) => edit(index, 1, e.target.value)}
            />
            {isNew ? (
              <span />
            ) : (
              <button
                type="button"
                className="row-x"
                title="Remove"
                onClick={() => onChange(rows.filter((_, i) => i !== index))}
              >
                ×
              </button>
            )}
          </div>
        );
      })}
    </div>
  );
}
