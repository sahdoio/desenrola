import { NextResponse, type NextRequest } from "next/server";
import { hasLocale, negotiateLocale } from "@/lib/i18n";

// Sends a path without a locale segment to the browser's best supported locale:
// "/" → "/en" for an English browser, "/pt-BR" otherwise.
export function proxy(request: NextRequest) {
  const { pathname } = request.nextUrl;
  const segment = pathname.split("/")[1] ?? "";
  if (hasLocale(segment)) return;

  const locale = negotiateLocale(request.headers.get("accept-language"));
  request.nextUrl.pathname = `/${locale}${pathname === "/" ? "" : pathname}`;

  return NextResponse.redirect(request.nextUrl);
}

export const config = {
  // Never the API proxy, Next.js internals or files with an extension.
  matcher: ["/((?!api|_next|.*\\..*).*)"],
};
