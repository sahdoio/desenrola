"use client";

import { useActionState, useId } from "react";
import { useRouter } from "next/navigation";
import { signIn } from "@/lib/api";
import type { Dictionary } from "@/lib/dictionaries";
import type { Locale } from "@/lib/i18n";
import styles from "../ui.module.css";
import { Field } from "./field";
import { emptyFormState, fromProblem, text, type FormState } from "./form-state";

type Props = {
  locale: Locale;
  labels: Dictionary["auth"];
};

// POST /api/session through the proxy; the API sets the session cookie in the browser.
export function SignInForm({ locale, labels }: Props) {
  const router = useRouter();
  const id = useId();

  async function submit(_previous: FormState, formData: FormData): Promise<FormState> {
    const values = { email: text(formData, "email") };
    try {
      const result = await signIn(values.email, text(formData, "password"), locale);
      if (!result.ok) return fromProblem(result.problem, values);
    } catch {
      return { ...emptyFormState, values, formError: labels.networkError };
    }

    router.replace(`/${locale}/dashboard`);
    router.refresh();
    return { ...emptyFormState, values, done: true };
  }

  const [state, action, pending] = useActionState(submit, emptyFormState);
  const busy = pending || state.done;

  return (
    <form className={styles.form} action={action} noValidate>
      <Field
        id={`${id}-email`}
        name="email"
        type="email"
        label={labels.fields.email}
        autoComplete="email"
        defaultValue={state.values.email}
        errors={state.fieldErrors.email}
      />
      <Field
        id={`${id}-password`}
        name="password"
        type="password"
        label={labels.fields.password}
        autoComplete="current-password"
        errors={state.fieldErrors.password}
      />
      {state.formError && (
        <p className={styles.formError} role="alert">
          {state.formError}
        </p>
      )}
      <button className={styles.button} type="submit" disabled={busy}>
        {busy ? labels.signIn.pending : labels.signIn.submit}
      </button>
    </form>
  );
}
