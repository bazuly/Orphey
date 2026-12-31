import type { HttpMethod, RequestDraft } from "../types";

export const METHODS: HttpMethod[] = ["get", "post", "put", "patch", "delete"];

const LEGACY_UNUSED_BODY = '{\n  "id": 1\n}';

export function sendsBody(method: HttpMethod): boolean {
  return method === "post" || method === "put" || method === "patch";
}

export function methodBodyTemplate(method: HttpMethod): string {
  switch (method) {
    case "get":
    case "delete":
      return "";
    case "post":
      return '{\n  "name": "Ada",\n  "email": "ada@example.com"\n}';
    case "put":
      return '{\n  "id": 1,\n  "name": "Ada",\n  "email": "ada@example.com"\n}';
    case "patch":
      return '{\n  "name": "Ada Lovelace"\n}';
  }
}

export function isReplaceableBody(method: HttpMethod, body: string): boolean {
  if (!body.trim() || body === methodBodyTemplate(method)) return true;
  return !sendsBody(method) && body === LEGACY_UNUSED_BODY;
}

export function normalizeDraft(draft: RequestDraft): RequestDraft {
  if (!sendsBody(draft.method) && draft.body === LEGACY_UNUSED_BODY) {
    return { ...draft, body: "" };
  }
  return draft;
}

export function defaultDraft(): RequestDraft {
  return {
    method: "get",
    url: "",
    headers: [],
    body: methodBodyTemplate("get"),
  };
}
