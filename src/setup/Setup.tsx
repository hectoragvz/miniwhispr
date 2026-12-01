import type { ReactNode } from "react";
import { KeyForm } from "../key/KeyForm";
import "./Setup.css";

/** Which setup steps are done, read live from the Keychain and macOS. */
export interface SetupStatus {
  groqKey: boolean;
  microphone: boolean;
  accessibility: boolean;
  /** "Select the previous input source" is not on Ctrl + Space. */
  ctrlSpaceFree: boolean;
}

interface Props {
  status: SetupStatus;
  /** Saves the Groq API key. Rejects with the reason it could not be saved. */
  onSaveKey: (key: string) => Promise<void>;
  onAllowMicrophone: () => void;
  onAllowAccessibility: () => void;
  onOpenKeyboardSettings: () => void;
  onDone: () => void;
}

interface Step {
  title: string;
  done: boolean;
  body: ReactNode;
  action?: { label: string; onClick: () => void };
}

/**
 * First-run setup: four steps, done in order, each ticked as soon as it is
 * done. Only the first step not done can be acted on.
 */
export function Setup({
  status,
  onSaveKey,
  onAllowMicrophone,
  onAllowAccessibility,
  onOpenKeyboardSettings,
  onDone,
}: Props) {
  const steps: Step[] = [
    {
      title: "Groq API key",
      done: status.groqKey,
      body: status.groqKey ? (
        <p className="setup-text">Saved in your macOS Keychain.</p>
      ) : (
        <KeyForm hasKey={false} onSave={onSaveKey} />
      ),
    },
    {
      title: "Microphone",
      done: status.microphone,
      body: <p className="setup-text">Lets Miniwhispr hear you while you hold Ctrl + Space.</p>,
      action: { label: "Allow", onClick: onAllowMicrophone },
    },
    {
      title: "Accessibility",
      done: status.accessibility,
      body: (
        <p className="setup-text">
          Lets Miniwhispr catch Ctrl + Space and type the text where you are. Turn on Miniwhispr
          in the list that opens.
        </p>
      ),
      action: { label: "Allow", onClick: onAllowAccessibility },
    },
    {
      title: "Ctrl + Space",
      done: status.ctrlSpaceFree,
      body: status.ctrlSpaceFree ? (
        <p className="setup-text">Ctrl + Space is free for Miniwhispr.</p>
      ) : (
        <p className="setup-text">
          macOS also uses Ctrl + Space to switch input sources. In Keyboard Settings, click
          Keyboard Shortcuts…, choose Input Sources, and turn off “Select the previous input
          source”.
        </p>
      ),
      action: { label: "Open Keyboard Settings", onClick: onOpenKeyboardSettings },
    },
  ];
  const current = steps.findIndex((step) => !step.done);

  return (
    <div className="setup">
      <h1 className="setup-title">Set up Miniwhispr</h1>
      <ol className="setup-steps">
        {steps.map((step, index) => (
          <li
            key={step.title}
            aria-label={step.title}
            className={`setup-step ${stepClass(index, current, step.done)}`}
          >
            <StepMark number={index + 1} done={step.done} />
            <div className="setup-step-content">
              <div className="setup-step-header">
                <h2 className="setup-step-title">{step.title}</h2>
                {step.action !== undefined && !step.done && (
                  <button
                    className="setup-button"
                    type="button"
                    disabled={index !== current}
                    onClick={step.action.onClick}
                  >
                    {step.action.label}
                  </button>
                )}
              </div>
              {step.body}
            </div>
          </li>
        ))}
      </ol>
      {current === -1 && (
        <div className="setup-footer">
          <span className="setup-text">All set. Hold Ctrl + Space to dictate.</span>
          <button className="setup-button setup-button-primary" type="button" onClick={onDone}>
            Done
          </button>
        </div>
      )}
    </div>
  );
}

function stepClass(index: number, current: number, done: boolean): string {
  if (done) {
    return "setup-step-done";
  }
  return index === current ? "setup-step-current" : "setup-step-later";
}

/** The step's number, or a check mark once it is done. */
function StepMark({ number, done }: { number: number; done: boolean }) {
  if (!done) {
    return <span className="setup-mark">{number}</span>;
  }
  return (
    <span className="setup-mark setup-mark-done" role="img" aria-label="Done">
      <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
        <path
          d="M2.5 6.2 5 8.6 9.5 3.6"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.8"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </svg>
    </span>
  );
}
