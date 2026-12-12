"use client";

import { useState, useTransition } from "react";
import { useRouter } from "next/navigation";
import { signOut } from "@/lib/api";
import type { Locale } from "@/lib/i18n";
import styles from "../ui.module.css";

type Props = {
  locale: Locale;
  label: string;
  pendingLabel: string;
  errorLabel: string;
};

// DELETE /api/session, then back to sign-in.
export function SignOutButton({ locale, label, pendingLabel, errorLabel }: Props) {
  const router = useRouter();
  const [pending, startTransition] = useTransition();
  const [failed, setFailed] = useState(false);

  function handleClick() {
    setFailed(false);
    startTransition(async () => {
      try {
        await signOut(locale);
        router.replace(`/${locale}/sign-in`);
        router.refresh();
      } catch {
        setFailed(true);
      }
    });
  }

  return (
    <>
      <button className={styles.buttonSecondary} type="button" onClick={handleClick} disabled={pending}>
        {pending ? pendingLabel : label}
      </button>
      {failed && (
        <p className={styles.formError} role="alert">
          {errorLabel}
        </p>
      )}
    </>
  );
}
