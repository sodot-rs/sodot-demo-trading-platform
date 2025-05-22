"use client";
import React from "react";

export function Card({
  children,
  className = "",
  id = "",
}: {
  children: React.ReactNode;
  className?: string;
  id?: string;
}) {
  return (
    <div
      id={id}
      className={
        "bg-white rounded-lg shadow-md w-full inset-shadow-sm max-w-lg p-6 " +
        className
      }
    >
      {children}
    </div>
  );
}
