import { authForScheme } from "../lib/auth";
import type { RequestAuth } from "../types";

export function AuthPane({
  auth,
  onChange,
}: {
  auth: RequestAuth;
  onChange: (auth: RequestAuth) => void;
}) {
  return (
    <div className="auth-pane">
      <select
        value={auth.scheme}
        onChange={(e) => onChange(authForScheme(auth, e.target.value))}
      >
        <option value="none">No Auth</option>
        <option value="bearer">Bearer Token</option>
        <option value="basic">Basic Auth</option>
        <option value="apikey">API Key</option>
      </select>
      {auth.scheme === "none" && <p className="auth-mode">No Auth</p>}
      {auth.scheme === "bearer" && (
        <label>
          <span>Token</span>
          <input
            type="password"
            placeholder="access token"
            value={auth.token}
            autoComplete="off"
            onChange={(e) => onChange({ scheme: "bearer", token: e.target.value })}
          />
        </label>
      )}
      {auth.scheme === "basic" && (
        <>
          <label>
            <span>Username</span>
            <input
              value={auth.username}
              autoComplete="off"
              onChange={(e) => onChange({ ...auth, username: e.target.value })}
            />
          </label>
          <label>
            <span>Password</span>
            <input
              type="password"
              value={auth.password}
              autoComplete="off"
              onChange={(e) => onChange({ ...auth, password: e.target.value })}
            />
          </label>
        </>
      )}
      {auth.scheme === "apikey" && (
        <>
          <label>
            <span>Key</span>
            <input
              placeholder="X-API-Key"
              value={auth.key}
              autoComplete="off"
              onChange={(e) => onChange({ ...auth, key: e.target.value })}
            />
          </label>
          <label>
            <span>Value</span>
            <input
              type="password"
              value={auth.value}
              autoComplete="off"
              onChange={(e) => onChange({ ...auth, value: e.target.value })}
            />
          </label>
          <label>
            <span>Add to</span>
            <select
              value={auth.location}
              onChange={(e) =>
                onChange({
                  ...auth,
                  location: e.target.value === "query" ? "query" : "header",
                })
              }
            >
              <option value="header">Header</option>
              <option value="query">Query Params</option>
            </select>
          </label>
        </>
      )}
    </div>
  );
}
