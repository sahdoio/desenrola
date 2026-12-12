"use client";

import { useActionState, useId } from "react";
import { useRouter } from "next/navigation";
import { signUp } from "@/lib/api";
import type { Dictionary } from "@/lib/dictionaries";
import type { Locale } from "@/lib/i18n";
import styles from "../ui.module.css";
import { Field } from "./field";
import { emptyFormState, fromProblem, text, type FormState } from "./form-state";

type Props = {
  locale: Locale;
  labels: Dictionary["auth"];
};

// POST /api/users through the proxy; the API creates the account and sets the session cookie.
export function SignUpForm({ locale, labels }: Props) {
  const router = useRouter();
  const id = useId();

  async function submit(_previous: FormState, formData: FormData): Promise<FormState> {
    const values = { name: text(formData, "name"), email: text(formData, "email") };
    try {
      const result = await signUp(
        {
          ...values,
          password: text(formData, "password"),
          password_confirmation: text(formData, "password_confirmation"),
        },
        locale,
      );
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
        id={`${id}-name`}
        name="name"
        label={labels.fields.name}
        autoComplete="name"
        defaultValue={state.values.name}
        errors={state.fieldErrors.name}
      />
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
        autoComplete="new-password"
        errors={state.fieldErrors.password}
      />
      <Field
        id={`${id}-password-confirmation`}
        name="password_confirmation"
        type="password"
        label={labels.fields.passwordConfirmation}
        autoComplete="new-password"
        errors={state.fieldErrors.password_confirmation}
      />
      {state.formError && (
        <p className={styles.formError} role="alert">
          {state.formError}
        </p>
      )}
      <button className={styles.button} type="submit" disabled={busy}>
        {busy ? labels.signUp.pending : labels.signUp.submit}
      </button>
    </form>
  );
}
