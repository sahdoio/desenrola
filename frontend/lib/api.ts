// The only module that calls the API. Requests go to the same-origin /api/* proxy and carry
// the page locale, so API messages come back in the page's language.
import type { Locale } from "./i18n";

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
