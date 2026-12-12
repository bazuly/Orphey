import type { LoadProgress, LoadReport } from "../api";
import { formatElapsed, formatSize, reportJson, statusText } from "../lib/format";
import type { ResponseSnapshot } from "../types";
import { CodeView } from "./CodeView";
import type { ResponseTabName } from "./tab";

export function ResponsePane({
  tab,
  response,
  loadReport,
  loadProgress,
  onTab,
}: {
  tab: ResponseTabName;
  response: ResponseSnapshot | null;
  loadReport: LoadReport | null;
  loadProgress: LoadProgress | null;
  onTab: (tab: ResponseTabName) => void;
}) {
  const statusClass =
    response && response.status >= 200 && response.status < 300 ? "status-ok" : "status-err";

  return (
    <aside className="response">
      <div className="response-head">
        <div className="tabs plain">
          <button type="button" className={tab === "body" ? "active" : ""} onClick={() => onTab("body")}>
            Response
          </button>
          <button
            type="button"
            className={tab === "headers" ? "active" : ""}
            onClick={() => onTab("headers")}
          >
            Headers{response ? ` ${response.headers.length}` : ""}
          </button>
          <button type="button" className={tab === "load" ? "active" : ""} onClick={() => onTab("load")}>
            Load
          </button>
        </div>
        {tab !== "load" && response && (
          <div className="spacer">
            <span className={statusClass}>{statusText(response.status)}</span>
            <span>{formatElapsed(response.elapsed_ms)}</span>
            <span>{formatSize(response.body)}</span>
          </div>
        )}
        {tab === "load" && loadProgress && (
          <div className="spacer">
            <span>
              {loadProgress.sent} / {loadProgress.total}
            </span>
            <span className="status-ok">{loadProgress.ok} OK</span>
            <span className={loadProgress.failed > 0 ? "status-err" : "status-ok"}>
              {loadProgress.failed} failed
            </span>
            <span>{loadProgress.inflight} in flight</span>
          </div>
        )}
        {tab === "load" && !loadProgress && loadReport && (
          <div className="spacer">
            <span className="status-ok">{loadReport.counted_ok} OK</span>
            <span className={loadReport.counted_failed > 0 ? "status-err" : "status-ok"}>
              {loadReport.counted_failed} failed
            </span>
            <span>{loadReport.rps.toFixed(1)} req/s</span>
            <span>{formatElapsed(loadReport.elapsed_ms)}</span>
            <span>{loadReport.auth}</span>
          </div>
        )}
      </div>
      {tab === "body" && !response && <p className="empty">Send a request to see the response</p>}
      {tab === "body" && response && <CodeView text={response.body} />}
      {tab === "headers" && !response && <p className="empty">Send a request to see the response</p>}
      {tab === "headers" && response && (
        <div className="header-list">
          {response.headers.length === 0 && <p className="empty">No headers</p>}
          {response.headers.map(([name, value], index) => (
            <div key={`${name}-${index}`}>
              <span className="name">{name}</span>
              <span>{value}</span>
            </div>
          ))}
        </div>
      )}
      {tab === "load" && loadProgress && (
        <p className="load-live">
          {loadProgress.sent} / {loadProgress.total} · {loadProgress.ok} OK · {loadProgress.failed} failed ·{" "}
          {loadProgress.inflight} in flight
        </p>
      )}
      {tab === "load" && !loadProgress && !loadReport && (
        <p className="empty">Run a load test to see the report</p>
      )}
      {tab === "load" && !loadProgress && loadReport && <CodeView text={reportJson(loadReport)} />}
    </aside>
  );
}
