import styles from "../ui.module.css";

type Props = {
  id: string;
  name: string;
  label: string;
  type?: "text" | "email" | "password";
  autoComplete: string;
  defaultValue?: string;
  // Translated messages from the API for this field.
  errors?: string[];
};

// A labelled input whose errors are tied to it for assistive technology.
export function Field({ id, name, label, type = "text", autoComplete, defaultValue, errors }: Props) {
  const errorId = `${id}-error`;
  const invalid = Boolean(errors?.length);

  return (
    <div className={styles.field}>
      <label className={styles.label} htmlFor={id}>
        {label}
      </label>
      <input
        className={styles.input}
        id={id}
        name={name}
        type={type}
        autoComplete={autoComplete}
        defaultValue={defaultValue}
        aria-invalid={invalid}
        aria-describedby={invalid ? errorId : undefined}
      />
      {invalid && (
        <p className={styles.fieldError} id={errorId}>
          {errors?.join(" ")}
        </p>
      )}
    </div>
  );
}
