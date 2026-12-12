import Link from "next/link";
import { notFound } from "next/navigation";
import { getDictionary } from "@/lib/dictionaries";
import { hasLocale } from "@/lib/i18n";
import { ApiStatus } from "./api-status";
import styles from "./page.module.css";
import ui from "./ui.module.css";

export default async function Home({ params }: PageProps<"/[lang]">) {
  const { lang } = await params;
  if (!hasLocale(lang)) notFound();
  const dictionary = await getDictionary(lang);

  return (
    <main className={styles.page}>
      <h1 className={styles.title}>Desenrola</h1>
      <p className={styles.tagline}>{dictionary.home.tagline}</p>
      <div className={ui.actions}>
        <Link className={ui.button} href={`/${lang}/sign-up`}>
          {dictionary.home.signUp}
        </Link>
        <Link className={ui.buttonSecondary} href={`/${lang}/sign-in`}>
          {dictionary.home.signIn}
        </Link>
      </div>
      <ApiStatus
        locale={lang}
        label={dictionary.home.apiLabel}
        labels={dictionary.home.apiStatus}
      />
    </main>
  );
}
