import { useState } from "react";

interface OnboardingProps {
  onComplete: () => void;
}

const STEPS = [
  {
    title: "Welcome to Personaliz",
    body: "I'm your desktop assistant. I turn plain English into OpenClaw automations—agents, schedules, and more. No CLI, no jargon.",
  },
  {
    title: "Local-first",
    body: "By default I use Phi-3 via Ollama on your machine. Add an API key later and I'll switch to external models automatically.",
  },
  {
    title: "You're in control",
    body: "I'll always ask for your approval before posting anything publicly. Every action is logged.",
  },
];

export function Onboarding({ onComplete }: OnboardingProps) {
  const [step, setStep] = useState(0);
  const current = STEPS[step];
  const isLast = step === STEPS.length - 1;

  const handleNext = () => {
    if (isLast) {
      onComplete();
    } else {
      setStep((s) => s + 1);
    }
  };

  return (
    <div className="onboarding">
      <div className="onboarding-card">
        <div className="onboarding-progress">
          {STEPS.map((_, i) => (
            <span
              key={i}
              className={`onboarding-dot ${i <= step ? "active" : ""}`}
              aria-hidden
            />
          ))}
        </div>
        <h1>{current.title}</h1>
        <p>{current.body}</p>
        <button type="button" className="onboarding-next" onClick={handleNext}>
          {isLast ? "Get started" : "Next"}
        </button>
      </div>
    </div>
  );
}
