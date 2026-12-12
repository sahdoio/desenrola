import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { getDictionary } from "@/lib/dictionaries";
import { hasLocale } from "@/lib/i18n";
import { RedirectIfSignedIn } from "../_auth/redirect-if-signed-in";
import { SignUpForm } from "../_auth/sign-up-form";
import styles from "../ui.module.css";

export async function generateMetadata({ params }: PageProps<"/[lang]/sign-up">): Promise<Metadata> {
  const { lang } = await params;
  if (!hasLocale(lang)) notFound();
  const dictionary = await getDictionary(lang);

  return { title: `${dictionary.auth.signUp.title} · Desenrola` };
}

export default async function SignUpPage({ params }: PageProps<"/[lang]/sign-up">) {
  const { lang } = await params;
  if (!hasLocale(lang)) notFound();
  const { auth } = await getDictionary(lang);

  return (
    <main className={styles.page}>
      <RedirectIfSignedIn locale={lang} />
      <Link className={styles.back} href={`/${lang}`}>
        ← {auth.back}
      </Link>
      <h1 className={styles.heading}>{auth.signUp.title}</h1>
      <SignUpForm locale={lang} labels={auth} />
      <p className={styles.switch}>
        {auth.signUp.switchPrompt} <Link href={`/${lang}/sign-in`}>{auth.signUp.switchLink}</Link>
      </p>
    </main>
  );
}
