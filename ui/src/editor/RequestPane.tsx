import { AuthPane } from "./AuthPane";
import { KvTable, type Pair } from "./KvTable";
import type { EditorTabName } from "./tab";
import type { QueryParam } from "../lib/url";
import type { RequestAuth, RequestDraft } from "../types";

const COMMON_HEADERS = [
  "Accept",
  "Accept-Encoding",
  "Accept-Language",
  "Authorization",
  "Cache-Control",
  "Content-Type",
  "Cookie",
  "Origin",
  "User-Agent",
  "X-API-Key",
  "X-Request-ID",
];

const COMMON_VALUES = [
  "application/json",
  "application/x-www-form-urlencoded",
  "multipart/form-data",
  "text/plain",
  "Bearer ",
  "Basic ",
  "no-cache",
  "gzip, deflate, br",
];

export function RequestPane({
  open,
  tab,
  draft,
  auth,
  path,
  params,
  onTab,
  onDraft,
  onParams,
  onAuth,
}: {
  open: boolean;
  tab: EditorTabName;
  draft: RequestDraft;
  auth: RequestAuth;
  path: string;
  params: QueryParam[];
  onTab: (tab: EditorTabName) => void;
  onDraft: (draft: RequestDraft) => void;
  onParams: (path: string, params: QueryParam[]) => void;
  onAuth: (auth: RequestAuth) => void;
}) {
  return (
    <div className="request-pane">
      <div className="tabs">
        <button type="button" className={tab === "params" ? "active" : ""} onClick={() => onTab("params")}>
          Params{params.length ? ` ${params.length}` : ""}
        </button>
        <button type="button" className={tab === "body" ? "active" : ""} onClick={() => onTab("body")}>
          Body
        </button>
        <button type="button" className={tab === "headers" ? "active" : ""} onClick={() => onTab("headers")}>
          Headers{draft.headers.length ? ` ${draft.headers.length}` : ""}
        </button>
        <button type="button" className={tab === "auth" ? "active" : ""} onClick={() => onTab("auth")}>
          Auth
        </button>
      </div>

      <div className="editor">
        {!open && <p className="empty">Open a request or press +</p>}
        {open && tab === "params" && (
          <>
            <p className="pane-hint">Query parameters stay in sync with the URL.</p>
            <KvTable
              rows={params.map((param): Pair => [param.name, param.value])}
              onChange={(rows) =>
                onParams(
                  path,
                  rows.map(([name, value]) => ({ name, value })),
                )
              }
            />
          </>
        )}
        {open && tab === "body" && (
          <textarea
            value={draft.body}
            spellCheck={false}
            onChange={(e) => onDraft({ ...draft, body: e.target.value })}
          />
        )}
        {open && tab === "headers" && (
          <>
            <p className="pane-hint">Start typing a key to see common headers.</p>
            <KvTable
              rows={draft.headers}
              keyList="common-headers"
              valueList="common-values"
              onChange={(headers) => onDraft({ ...draft, headers })}
            />
            <datalist id="common-headers">
              {COMMON_HEADERS.map((name) => (
                <option key={name} value={name} />
              ))}
            </datalist>
            <datalist id="common-values">
              {COMMON_VALUES.map((value) => (
                <option key={value} value={value} />
              ))}
            </datalist>
          </>
        )}
        {open && tab === "auth" && <AuthPane auth={auth} onChange={onAuth} />}
      </div>
    </div>
  );
}
