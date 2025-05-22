import React from "react";

interface ErrorDisplayProps {
  message: string | null;
  title?: string;
  className?: string;
  mode?: "light" | "dark";
}

export default function ErrorDisplay({
  message,
  className = "",
  title = "",
  mode = "dark",
}: ErrorDisplayProps) {
  if (!message && !title) {
    return null;
  }

  const baseClasses =
    "flex flex-col items-center text-center space-y-2 p-3 rounded-md text-sm shadow mx-auto max-w-lg";

  let modeSpecificClasses = "";
  let iconModeSpecificClass = "";

  if (mode === "light") {
    modeSpecificClasses = "bg-red-100 text-red-700 border border-red-300";
    iconModeSpecificClass = "text-red-500";
  } else {
    modeSpecificClasses = "bg-red-900/30 text-red-300 border border-red-500/50";
    iconModeSpecificClass = "text-red-400";
  }

  return (
    <div
      className={`${baseClasses} ${modeSpecificClasses} ${className}`}
      role="alert"
    >
      <div className="flex items-center space-x-1.5">
        <div className="flex-shrink-0">
          <svg
            xmlns="http://www.w3.org/2000/svg"
            viewBox="0 0 20 20"
            fill="currentColor"
            className={`w-5 h-5 ${iconModeSpecificClass}`}
          >
            <path
              fillRule="evenodd"
              d="M8.485 2.495c.673-1.167 2.357-1.167 3.03 0l6.28 10.875c.673 1.167-.17 2.625-1.516 2.625H3.72c-1.347 0-2.189-1.458-1.515-2.625l6.28-10.875ZM10 14a1 1 0 1 1 0-2 1 1 0 0 1 0 2Zm0-5a1 1 0 0 0-1 1v2a1 1 0 0 0 2 0V10a1 1 0 0 0-1-1Z"
              clipRule="evenodd"
            />
          </svg>
        </div>
        {title && <h4 className="font-semibold">{title}</h4>}
      </div>
      {message && <div>{message}</div>}
    </div>
  );
}
