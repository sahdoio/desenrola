// Server-side read of the signed-in user. It forwards the browser's session cookie to the Rust
// API directly (API_URL), so Server Components know who is signed in. next/headers only works
// on the server, so importing this from a Client Component fails.
import { cookies } from "next/headers";
import type { User } from "./api";
import type { Locale } from "./i18n";

// The cookie the API sets on sign-up and sign-in (issue #1 contract).
export const sessionCookie = "DESENROLASID";

const apiURL = process.env.API_URL ?? "http://localhost:8092";

// Returns the signed-in user, or null for a visitor, an expired session or an unreachable API.
export async function getCurrentUser(locale: Locale): Promise<User | null> {
  const token = (await cookies()).get(sessionCookie)?.value;
  if (!token) return null;

  try {
    const response = await fetch(`${apiURL}/api/session`, {
      headers: { Cookie: `${sessionCookie}=${token}`, "Accept-Language": locale },
      cache: "no-store",
    });
    if (!response.ok) return null;
    const body: { user: User } = await response.json();

    return body.user;
  } catch (error) {
    console.error("session lookup failed", error);
    return null;
  }
}
