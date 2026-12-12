import type { LoadProgress, LoadReport } from "../api";
import type { RequestAuth, RequestDraft, ResponseSnapshot } from "../types";

export type EditorTabName = "params" | "body" | "headers" | "auth";
export type ResponseTabName = "body" | "headers" | "load";

export type EditorTab = {
  key: string;
  savedId: string | null;
  roomId: string;
  name: string;
  draft: RequestDraft;
  auth: RequestAuth;
  response: ResponseSnapshot | null;
  loadReport: LoadReport | null;
  loadProgress: LoadProgress | null;
};
