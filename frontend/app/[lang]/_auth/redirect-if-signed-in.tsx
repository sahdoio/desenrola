import { redirect } from "next/navigation";
import type { Locale } from "@/lib/i18n";
import { getCurrentUser } from "@/lib/session";

// Sends a signed-in person from the sign-in and sign-up pages to their dashboard.
export async function RedirectIfSignedIn({ locale }: { locale: Locale }) {
  if (await getCurrentUser(locale)) redirect(`/${locale}/dashboard`);

  return null;
}
