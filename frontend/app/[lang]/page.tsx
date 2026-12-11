import { notFound } from "next/navigation";
import { getDictionary } from "@/lib/dictionaries";
import { hasLocale } from "@/lib/i18n";
import { ApiStatus } from "./api-status";
import styles from "./page.module.css";

export default async function Home({ params }: PageProps<"/[lang]">) {
  const { lang } = await params;
  if (!hasLocale(lang)) notFound();
  const dictionary = await getDictionary(lang);

  return (
    <main className={styles.page}>
      <h1 className={styles.title}>Desenrola</h1>
      <p className={styles.tagline}>{dictionary.home.tagline}</p>
      <ApiStatus
        locale={lang}
        label={dictionary.home.apiLabel}
        labels={dictionary.home.apiStatus}
      />
    </main>
  );
}
