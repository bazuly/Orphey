export type QueryParam = { name: string; value: string };

export function splitUrl(url: string): { path: string; params: QueryParam[] } {
  const q = url.indexOf("?");
  if (q < 0) return { path: url, params: [] };
  const path = url.slice(0, q);
  const raw = url.slice(q + 1);
  if (!raw) return { path, params: [] };
  const params = raw.split("&").map((part) => {
    const eq = part.indexOf("=");
    if (eq < 0) return { name: decodeURIComponent(part), value: "" };
    return {
      name: decodeURIComponent(part.slice(0, eq)),
      value: decodeURIComponent(part.slice(eq + 1)),
    };
  });
  return { path, params };
}

export function joinUrl(path: string, params: QueryParam[]): string {
  const query = params
    .filter((param) => param.name.trim() || param.value.trim())
    .map((param) => `${encodeURIComponent(param.name)}=${encodeURIComponent(param.value)}`)
    .join("&");
  return query ? `${path}?${query}` : path;
}
