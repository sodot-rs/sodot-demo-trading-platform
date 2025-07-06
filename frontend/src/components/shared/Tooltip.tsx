import React from "react";

export default function Tooltip({
  children,
  text,
  show = false,
}: {
  children: React.ReactNode;
  text: string;
  show?: boolean;
}) {
  return (
    <div className="relative group block w-full">
      {children}
      {show && (
        <div className="absolute left-1/2 -translate-x-1/2 bottom-full mb-3 z-50">
          <div className="relative">
            <div className="bg-gray-900 text-white text-xs rounded px-3 py-2 shadow-lg whitespace-pre-line">
              {text}
            </div>
            <div className="absolute left-1/2 -translate-x-1/2 top-full w-0 h-0 border-x-8 border-x-transparent border-t-8 border-t-gray-900"></div>
          </div>
        </div>
      )}
    </div>
  );
}
