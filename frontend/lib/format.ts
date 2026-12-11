// The only place that formats money and dates for display. Amounts travel as integer cents
// and dates as ISO "YYYY-MM-DD" strings, exactly as the API sends them.
import type { Locale } from "./i18n";

const currency = "BRL";

export function formatMoney(cents: number, locale: Locale): string {
  return new Intl.NumberFormat(locale, { style: "currency", currency }).format(cents / 100);
}

// Parsed as a calendar date, never through Date(), so no time zone can shift the day.
export function formatDate(isoDate: string, locale: Locale): string {
  const [year, month, day] = isoDate.split("-").map(Number);

  return new Intl.DateTimeFormat(locale, { timeZone: "UTC" }).format(
    new Date(Date.UTC(year, month - 1, day)),
  );
}
