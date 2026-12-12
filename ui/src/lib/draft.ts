import type { HttpMethod, RequestDraft } from "../types";

export const METHODS: HttpMethod[] = ["get", "post", "put", "patch", "delete"];

export function methodBodyTemplate(method: HttpMethod): string {
  switch (method) {
    case "get":
      return '{\n  "id": 1\n}';
    case "post":
      return '{\n  "name": "Ada",\n  "email": "ada@example.com"\n}';
    case "put":
      return '{\n  "id": 1,\n  "name": "Ada",\n  "email": "ada@example.com"\n}';
    case "patch":
      return '{\n  "name": "Ada Lovelace"\n}';
    case "delete":
      return '{\n  "id": 1\n}';
  }
}

export function defaultDraft(): RequestDraft {
  return {
    method: "get",
    url: "",
    headers: [],
    body: methodBodyTemplate("get"),
  };
}
