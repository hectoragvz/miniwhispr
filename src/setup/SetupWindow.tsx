import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Setup, type SetupStatus } from "./Setup";

/** How often the check marks are refreshed, to follow System Settings. */
const REFRESH_MS = 1000;

/**
 * The first-run setup window's page. The window opens hidden; once the page
 * has its first status it asks to be fitted and shown, and refits whenever
 * its height changes.
 */
export function SetupWindow() {
  const [status, setStatus] = useState<SetupStatus | null>(null);
  const page = useRef<HTMLDivElement>(null);

  useEffect(() => {
    // Each check waits for the last one to answer, so slow checks never
    // pile up.
    let stopped = false;
    let timer: ReturnType<typeof setTimeout>;
    const refresh = () =>
      invoke<SetupStatus>("setup_status")
        .then(
          (next) => {
            if (!stopped) {
              setStatus(next);
            }
          },
          (reason: unknown) => console.error("Could not read the setup status:", reason),
        )
        .finally(() => {
          if (!stopped) {
            timer = setTimeout(refresh, REFRESH_MS);
          }
        });
    void refresh();
    return () => {
      stopped = true;
      clearTimeout(timer);
    };
  }, []);

  const loaded = status !== null;
  useEffect(() => {
    const content = page.current;
    if (!loaded || content === null) {
      return;
    }
    const fit = () =>
      invoke("fit_window", {
        contentHeight: content.getBoundingClientRect().height,
        visibleHeight: window.innerHeight,
      }).catch((reason: unknown) => console.error("Could not fit the window:", reason));
    const observer = new ResizeObserver(fit);
    observer.observe(content);
    return () => observer.disconnect();
  }, [loaded]);

  return (
    <div ref={page}>
      {status !== null && (
        <Setup
          status={status}
          onSaveKey={(key) =>
            invoke<void>("save_groq_key", { key }).then(() =>
              setStatus((current) => current && { ...current, groqKey: true }),
            )
          }
          onAllowMicrophone={() => void invoke("allow_microphone")}
          onAllowAccessibility={() => void invoke("allow_accessibility")}
          onOpenKeyboardSettings={() => void invoke("open_keyboard_settings")}
          onDone={() => void invoke("close_setup_window")}
        />
      )}
    </div>
  );
}
