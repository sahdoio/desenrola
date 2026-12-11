"use client";

import { useEffect, useState } from "react";
import { getHealth } from "@/lib/api";
import type { Locale } from "@/lib/i18n";
import styles from "./page.module.css";

type State = "checking" | "online" | "offline";

type Props = {
  locale: Locale;
  label: string;
  labels: Record<State, string>;
};

// Asks the Rust API, through the /api/* proxy, whether it is up.
export function ApiStatus({ locale, label, labels }: Props) {
  const [state, setState] = useState<State>("checking");

  useEffect(() => {
    const controller = new AbortController();

    getHealth(locale, controller.signal)
      .then((online) => setState(online ? "online" : "offline"))
      .catch((error: unknown) => {
        if (!controller.signal.aborted) {
          console.warn("API health check failed", error);
          setState("offline");
        }
      });

    return () => controller.abort();
  }, [locale]);

  const tone = state === "online" ? styles.online : state === "offline" ? styles.offline : "";

  return (
    <p className={styles.status} role="status">
      {label}: <strong className={tone}>{labels[state]}</strong>
    </p>
  );
}
