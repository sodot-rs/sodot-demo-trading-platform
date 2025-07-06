"use client";

import React, { useEffect, useState, useRef, useCallback } from "react";
import { useTutorial } from "@/components/context/TutorialContext";

export interface TutorialStep {
  title: string;
  description: React.ReactNode;
  position?: { top: string; left: string };
  elementId?: string;
}

interface TutorialOverlayProps {
  tutorialSteps: TutorialStep[];
  showOnlyStep?: number;
  showFinishButton?: boolean;
  minStep?: number;
}

export default function TutorialOverlay({
  tutorialSteps,
  showOnlyStep,
  showFinishButton = true,
  minStep = 0,
}: TutorialOverlayProps) {
  const {
    isTutorialMode,
    currentStep,
    nextStep,
    prevStep,
    endTutorial,
    setCurrentStepObject,
  } = useTutorial();

  const [popupPosition, setPopupPosition] = useState<{
    top?: string;
    bottom?: string;
    left?: string;
    transform?: string;
  }>({
    top: "50%",
    left: "50%",
  });
  const popupRef = useRef<HTMLDivElement>(null);

  const stepIndex = showOnlyStep ?? currentStep;
  const currentStepData = tutorialSteps[stepIndex];
  const currentElementId = currentStepData?.elementId;

  useEffect(() => {
    if (currentStepData) {
      setCurrentStepObject(currentStepData);
    }
  }, [currentStepData, setCurrentStepObject]);

  const reposition = useCallback(() => {
    if (!isTutorialMode) return;
    if (!currentStepData) return;

    const vw = window.innerWidth;

    if (vw < 640) {
      setPopupPosition({
        bottom: "16px",
        left: "50%",
        transform: "translateX(-50%)",
      });
      return;
    }

    const el = currentElementId && document.getElementById(currentElementId);
    const margin = 16;

    if (el && popupRef.current) {
      const rect = el.getBoundingClientRect();
      const ph = popupRef.current.offsetHeight;
      const pw = popupRef.current.offsetWidth;
      const vh = window.innerHeight;

      let top = rect.bottom + margin;
      if (top + ph > vh - margin) top = rect.top - ph - margin;
      top = Math.max(margin, Math.min(top, vh - ph - margin));

      let left = rect.left;
      if (left + pw > vw - margin) left = rect.right - pw;
      left = Math.max(margin, Math.min(left, vw - pw - margin));

      setPopupPosition({
        top: `${top}px`,
        left: `${left}px`,
      });
    } else if (currentStepData.position) {
      setPopupPosition({
        top: currentStepData.position.top,
        left: currentStepData.position.left,
      });
    }
  }, [isTutorialMode, currentStepData, currentElementId, popupRef]);

  useEffect(() => {
    reposition();
    window.addEventListener("resize", reposition);
    window.addEventListener("scroll", reposition);
    const el = currentElementId && document.getElementById(currentElementId);
    const popup = popupRef.current;

    let elObserver: ResizeObserver | null = null;
    let popupObserver: ResizeObserver | null = null;

    if (el) {
      elObserver = new ResizeObserver(reposition);
      elObserver.observe(el);
    }
    if (popup) {
      popupObserver = new ResizeObserver(reposition);
      popupObserver.observe(popup);
    }

    return () => {
      window.removeEventListener("resize", reposition);
      window.removeEventListener("scroll", reposition);
      if (elObserver && el) elObserver.disconnect();
      if (popupObserver && popup) popupObserver.disconnect();
    };
  }, [
    isTutorialMode,
    currentStep,
    tutorialSteps,
    currentElementId,
    reposition,
  ]);

  if (!isTutorialMode || tutorialSteps.length === 0 || !currentStepData) {
    return null;
  }

  const isLastStep = stepIndex === tutorialSteps.length - 1;

  return (
    <div className="fixed inset-0 z-50">
      <div
        className="absolute inset-0 backdrop-blur-sm pointer-events-none"
        style={{ zIndex: 10 }}
      />

      {currentElementId && (
        <style>
          {`
            #${currentElementId} {
              position: relative !important;
              z-index: 60;
              filter: none !important;
              box-shadow: 
                0 0 0 3px rgba(255,255,255,0.85),
                0 0 0 7px rgba(59,130,246,0.7) !important;
              border-radius: 4px;
              transition: box-shadow 0.3s ease-in-out;
            }
          `}
        </style>
      )}

      <div
        ref={popupRef}
        className="
          absolute bg-white p-6 rounded-lg 
          shadow-[0_10px_30px_rgba(0,0,0,0.25)] 
          max-w-[90%] sm:max-w-lg md:max-w-xl lg:max-w-2xl 
          z-20
        "
        style={{
          top: popupPosition.top,
          bottom: popupPosition.bottom,
          left: popupPosition.left,
          transform: popupPosition.transform,
        }}
        role="dialog"
        aria-labelledby="tutorial-title"
        aria-describedby="tutorial-description"
        aria-modal="true"
      >
        <h2
          id="tutorial-title"
          className="text-xl font-semibold text-gray-800 mb-2"
        >
          {currentStepData.title}
        </h2>
        <div
          id="tutorial-description"
          className="text-sm text-gray-600 leading-relaxed"
        >
          {currentStepData.description}
        </div>
        <div className="flex justify-between items-center mt-6 pt-4 border-t border-gray-200">
          <button
            onClick={prevStep}
            disabled={stepIndex <= minStep}
            className={`px-4 py-2 text-sm font-medium rounded-md transition-colors duration-150 ease-in-out ${
              stepIndex <= minStep
                ? "bg-gray-200 text-gray-500 cursor-not-allowed"
                : "bg-gray-100 text-gray-700 hover:bg-gray-200 focus:ring-2 focus:ring-gray-300"
            }`}
          >
            Previous
          </button>
          {showFinishButton && isLastStep ? (
            <button
              onClick={endTutorial}
              className="ml-2 px-4 py-2 text-sm font-medium text-white bg-red-600 rounded-md hover:bg-red-700 focus:ring-2 focus:ring-red-500 focus:ring-opacity-50 transition-colors duration-150 ease-in-out"
            >
              Finish
            </button>
          ) : (
            <button
              onClick={nextStep}
              className="ml-2 px-4 py-2 text-sm font-medium text-white bg-blue-600 rounded-md hover:bg-blue-700 focus:ring-2 focus:ring-blue-500 focus:ring-opacity-50 transition-colors duration-150 ease-in-out"
            >
              Next
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
