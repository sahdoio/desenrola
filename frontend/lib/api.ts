// The only module that calls the API from the browser. Requests go to the same-origin /api/*
// proxy and carry the page locale, so API messages come back in the page's language.
import type { Locale } from "./i18n";

export type User = {
  id: string;
  name: string;
  email: string;
  created_at: string;
};

// application/problem+json, as every API error is shaped.
export type Problem = {
  title: string;
  code: string;
  detail: string;
  errors?: Record<string, string[]>;
};

export type UserResult = { ok: true; user: User } | { ok: false; problem: Problem };

export function apiFetch(path: string, locale: Locale, init: RequestInit = {}): Promise<Response> {
  const headers = new Headers(init.headers);
  headers.set("Accept-Language", locale);

  return fetch(`/api${path}`, { ...init, headers, cache: "no-store" });
}

export async function getHealth(locale: Locale, signal?: AbortSignal): Promise<boolean> {
  const response = await apiFetch("/health", locale, { signal });
  if (!response.ok) return false;
  const body: { status?: string } = await response.json();

  return body.status === "ok";
}

// Writes must be application/json: the API refuses anything else (CSRF defence).
function sendJSON(path: string, method: string, locale: Locale, body: unknown): Promise<Response> {
  return apiFetch(path, locale, {
    method,
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
}

async function readUser(response: Response): Promise<UserResult> {
  if (response.ok) {
    const body: { user: User } = await response.json();
    return { ok: true, user: body.user };
  }

  return { ok: false, problem: await response.json() };
}

export type SignUpInput = {
  name: string;
  email: string;
  password: string;
  password_confirmation: string;
};

// POST /api/users: creates the account (and its workspace) and starts its session.
// Throws on network failure.
export async function signUp(input: SignUpInput, locale: Locale): Promise<UserResult> {
  return readUser(await sendJSON("/users", "POST", locale, input));
}

// POST /api/session: signs in. Throws on network failure.
export async function signIn(email: string, password: string, locale: Locale): Promise<UserResult> {
  return readUser(await sendJSON("/session", "POST", locale, { email, password }));
}

// DELETE /api/session: signs out; idempotent. Throws on network failure.
export async function signOut(locale: Locale): Promise<void> {
  const response = await sendJSON("/session", "DELETE", locale, {});
  if (!response.ok) throw new Error(`sign out failed: ${response.status}`);
}
