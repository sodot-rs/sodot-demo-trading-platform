"use client";
import React, { createContext, useContext, useState } from "react";

interface TutorialContextProps {
  isTutorialMode: boolean;
  currentStep: number;
  nextStep(): void;
  prevStep(): void;
  endTutorial(): void;
  toggleTutorialMode(startAt?: number): void;
  goToStep(step: number): void;
}

const TutorialContext = createContext<TutorialContextProps | undefined>(
  undefined
);

export const TutorialProvider: React.FC<{ children: React.ReactNode }> = ({
  children,
}) => {
  const [isTutorialMode, setIsTutorialMode] = useState(false);
  const [currentStep, setCurrentStep] = useState(0);

  const nextStep = () => setCurrentStep((s) => s + 1);
  const prevStep = () => setCurrentStep((s) => Math.max(0, s - 1));
  const endTutorial = () => {
    setIsTutorialMode(false);
    setCurrentStep(0);
  };
  const toggleTutorialMode = (startAt: number = 0) => {
    const turningOn = !isTutorialMode;
    setIsTutorialMode(turningOn);
    setCurrentStep(turningOn ? startAt : 0);
  };

  const goToStep = (step: number) => {
    setCurrentStep(step);
  };

  return (
    <TutorialContext.Provider
      value={{
        isTutorialMode,
        currentStep,
        nextStep,
        prevStep,
        endTutorial,
        toggleTutorialMode,
        goToStep,
      }}
    >
      {children}
    </TutorialContext.Provider>
  );
};

export const useTutorial = () => {
  const ctx = useContext(TutorialContext);
  if (!ctx) throw new Error("useTutorial must be inside TutorialProvider");
  return ctx;
};
