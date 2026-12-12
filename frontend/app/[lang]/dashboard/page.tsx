import type { Metadata } from "next";
import { notFound, redirect } from "next/navigation";
import { getDictionary } from "@/lib/dictionaries";
import { hasLocale, interpolate } from "@/lib/i18n";
import { getCurrentUser } from "@/lib/session";
import styles from "../ui.module.css";
import { SignOutButton } from "./sign-out-button";

export async function generateMetadata({ params }: PageProps<"/[lang]/dashboard">): Promise<Metadata> {
  const { lang } = await params;
  if (!hasLocale(lang)) notFound();
  const dictionary = await getDictionary(lang);

  return { title: `${dictionary.dashboard.title} · Desenrola` };
}

// Private: a visitor, or a session the API no longer accepts, goes to sign-in.
export default async function DashboardPage({ params }: PageProps<"/[lang]/dashboard">) {
  const { lang } = await params;
  if (!hasLocale(lang)) notFound();
  const user = await getCurrentUser(lang);
  if (!user) redirect(`/${lang}/sign-in`);
  const { dashboard, auth } = await getDictionary(lang);

  return (
    <main className={styles.page}>
      <h1 className={styles.heading}>{interpolate(dashboard.greeting, { name: user.name })}</h1>
      <p className={styles.muted}>{interpolate(dashboard.signedInAs, { email: user.email })}</p>
      <p className={styles.muted}>{dashboard.comingSoon}</p>
      <SignOutButton
        locale={lang}
        label={dashboard.signOut}
        pendingLabel={dashboard.signingOut}
        errorLabel={auth.networkError}
      />
    </main>
  );
}
