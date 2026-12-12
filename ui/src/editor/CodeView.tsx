export function CodeView({ text }: { text: string }) {
  const lines = text.length ? text.split("\n") : [""];
  const looksJson = text.trim().startsWith("{") || text.trim().startsWith("[");
  return (
    <div className="code">
      {lines.map((line, index) => (
        <div className="code-line" key={index}>
          <span className="ln">{index + 1}</span>
          {looksJson ? <JsonLine line={line} /> : <span className="src">{line || " "}</span>}
        </div>
      ))}
    </div>
  );
}

function JsonLine({ line }: { line: string }) {
  const re =
    /("(?:\\.|[^"\\])*")(\s*:)?|\b(-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)\b|\b(true|false|null)\b/g;
  const parts: { text: string; cls?: string }[] = [];
  let last = 0;
  for (const match of line.matchAll(re)) {
    const index = match.index ?? 0;
    if (index > last) parts.push({ text: line.slice(last, index) });
    if (match[1] && match[2]) parts.push({ text: match[1], cls: "tok-key" }, { text: match[2] });
    else if (match[1]) parts.push({ text: match[1], cls: "tok-str" });
    else if (match[3]) parts.push({ text: match[3], cls: "tok-num" });
    else if (match[4]) parts.push({ text: match[4], cls: "tok-bool" });
    last = index + match[0].length;
  }
  if (last < line.length) parts.push({ text: line.slice(last) });
  if (parts.length === 0) parts.push({ text: " " });
  return (
    <span className="src">
      {parts.map((part, index) =>
        part.cls ? (
          <span key={index} className={part.cls}>
            {part.text}
          </span>
        ) : (
          <span key={index}>{part.text}</span>
        ),
      )}
    </span>
  );
}
