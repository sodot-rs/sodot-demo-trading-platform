"use client";
import { useTutorial } from "@/components/context/TutorialContext";
import { usePathname } from "next/navigation";
import { landingSteps } from "@/components/layout/AppTutorialOverlay";

export default function TutorialToggle() {
  const pathname = usePathname();
  const { isTutorialMode, toggleTutorialMode } = useTutorial();
  const startAt = pathname.startsWith("/home") ? landingSteps.length : 0;
  return (
    <button
      id="tutorial-toggle-button"
      onClick={() => toggleTutorialMode(startAt)}
      className="relative z-60 pointer-events-auto font-bold text-white bg-blue-600 hover:bg-blue-700 active:bg-blue-800 transition duration-150 rounded-md px-4 py-2 shadow-md hover:scale-105"
    >
      {isTutorialMode ? "Exit Tutorial" : "Enter Tutorial"}
    </button>
  );
}
