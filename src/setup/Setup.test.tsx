import { fireEvent, render, screen, within } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { Setup, type SetupStatus } from "./Setup";

const nothingDone: SetupStatus = {
  groqKey: false,
  microphone: false,
  accessibility: false,
  ctrlSpaceFree: false,
};

function renderSetup(status: Partial<SetupStatus> = {}) {
  const handlers = {
    onSaveKey: vi.fn(() => Promise.resolve()),
    onAllowMicrophone: vi.fn(),
    onAllowAccessibility: vi.fn(),
    onOpenKeyboardSettings: vi.fn(),
    onDone: vi.fn(),
  };
  render(<Setup status={{ ...nothingDone, ...status }} {...handlers} />);
  return handlers;
}

function step(name: string): HTMLElement {
  return screen.getByRole("listitem", { name });
}

test("the four steps come in order", () => {
  renderSetup();

  expect(screen.getAllByRole("listitem").map((item) => item.getAttribute("aria-label"))).toEqual([
    "Groq API key",
    "Microphone",
    "Accessibility",
    "Ctrl + Space",
  ]);
});

test("each step has a check mark only once it is done", () => {
  renderSetup({ groqKey: true, accessibility: true });

  const checked = screen
    .getAllByRole("listitem")
    .map((item) => within(item).queryByRole("img", { name: "Done" }) !== null);

  expect(checked).toEqual([true, false, true, false]);
});

test("step one saves the Groq API key with the key form", () => {
  const { onSaveKey } = renderSetup();

  fireEvent.change(within(step("Groq API key")).getByLabelText("Groq API key"), {
    target: { value: "gsk_abc" },
  });
  fireEvent.click(within(step("Groq API key")).getByRole("button", { name: "Save" }));

  expect(onSaveKey).toHaveBeenCalledWith("gsk_abc");
});

test("a saved key shows no key form", () => {
  renderSetup({ groqKey: true });

  expect(within(step("Groq API key")).queryByRole("button", { name: "Save" })).toBeNull();
});

test("the Microphone step asks for the Microphone permission", () => {
  const { onAllowMicrophone } = renderSetup({ groqKey: true });

  fireEvent.click(within(step("Microphone")).getByRole("button", { name: "Allow" }));

  expect(onAllowMicrophone).toHaveBeenCalled();
});

test("the Accessibility step asks for the Accessibility permission", () => {
  const { onAllowAccessibility } = renderSetup({ groqKey: true, microphone: true });

  fireEvent.click(within(step("Accessibility")).getByRole("button", { name: "Allow" }));

  expect(onAllowAccessibility).toHaveBeenCalled();
});

test("only the first step not done can be acted on", () => {
  renderSetup({ groqKey: true });

  const buttons = [
    within(step("Microphone")).getByRole("button", { name: "Allow" }),
    within(step("Accessibility")).getByRole("button", { name: "Allow" }),
    within(step("Ctrl + Space")).getByRole("button", { name: "Open Keyboard Settings" }),
  ];

  expect(buttons.map((button) => (button as HTMLButtonElement).disabled)).toEqual([
    false,
    true,
    true,
  ]);
});

test("the Ctrl + Space step explains how to turn the input-source shortcut off", () => {
  const { onOpenKeyboardSettings } = renderSetup({
    groqKey: true,
    microphone: true,
    accessibility: true,
  });

  expect(step("Ctrl + Space").textContent).toContain(
    "turn off “Select the previous input source”",
  );
  fireEvent.click(within(step("Ctrl + Space")).getByRole("button", { name: "Open Keyboard Settings" }));

  expect(onOpenKeyboardSettings).toHaveBeenCalled();
});

test("Done does not appear while a step is not done", () => {
  renderSetup({ groqKey: true, microphone: true, accessibility: true });

  expect(screen.queryByRole("button", { name: "Done" })).toBeNull();
});

test("Done closes setup once every step is done", () => {
  const { onDone } = renderSetup({
    groqKey: true,
    microphone: true,
    accessibility: true,
    ctrlSpaceFree: true,
  });

  fireEvent.click(screen.getByRole("button", { name: "Done" }));

  expect(onDone).toHaveBeenCalled();
});
