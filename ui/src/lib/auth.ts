import type { RequestAuth } from "../types";

export const NO_AUTH: RequestAuth = { scheme: "none" };

export function authForScheme(current: RequestAuth, scheme: string): RequestAuth {
  if (scheme === "bearer") {
    return {
      scheme: "bearer",
      token: current.scheme === "bearer" ? current.token : "",
    };
  }
  if (scheme === "basic") {
    return current.scheme === "basic"
      ? current
      : { scheme: "basic", username: "", password: "" };
  }
  if (scheme === "apikey") {
    return current.scheme === "apikey"
      ? current
      : { scheme: "apikey", key: "", value: "", location: "header" };
  }
  return NO_AUTH;
}
