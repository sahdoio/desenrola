import type { Problem } from "@/lib/api";

// What a sign-in or sign-up form shows after a submission.
export type FormState = {
  // Values to put back in the fields (React resets a form after its action). Never passwords.
  values: Record<string, string>;
  // Translated messages per API field name.
  fieldErrors: Record<string, string[]>;
  // A translated message that belongs to no single field.
  formError: string | null;
  // The request succeeded and the page is navigating away.
  done: boolean;
};

export const emptyFormState: FormState = { values: {}, fieldErrors: {}, formError: null, done: false };

// Field errors go next to their fields; anything else is shown above the submit button.
export function fromProblem(problem: Problem, values: Record<string, string>): FormState {
  if (problem.errors && Object.keys(problem.errors).length > 0) {
    return { values, fieldErrors: problem.errors, formError: null, done: false };
  }

  return { values, fieldErrors: {}, formError: problem.detail, done: false };
}

export function text(formData: FormData, name: string): string {
  const value = formData.get(name);

  return typeof value === "string" ? value : "";
}
