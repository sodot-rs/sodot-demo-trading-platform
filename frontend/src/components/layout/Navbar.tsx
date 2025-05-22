"use client";

import React from "react";
import Link from "next/link";
import { useAuthContext } from "@/components/context/AuthContext";
import { useRouter } from "next/navigation";
import TutorialToggle from "./TutorialToggle";

export default function Navbar() {
  const { apiKeyId, clearApiKeyId } = useAuthContext();
  const router = useRouter();

  const handleLogout = () => {
    clearApiKeyId();
    router.push("/");
  };

  return (
    <nav className="fixed top-0 w-full z-60 bg-gray-800 text-white shadow-lg sticky">
      <div className=" flex items-center justify-between h-16 mx-8">
        <Link
          href={apiKeyId ? "/home" : "/"}
          className="font-bold text-xl text-blue-500 hover:text-blue-400"
        >
          <img src="/logo.png" alt="logo" className="h-8 w-auto inline-block" />
        </Link>
        <div className="flex items-center space-x-2">
          <TutorialToggle />
          {apiKeyId && (
            <button
              className="font-[family-name:var(--font-geist-sans)] text-gray-300 hover:bg-gray-700 hover:text-white px-3 py-2 rounded-md text-nd font-medium"
              onClick={handleLogout}
            >
              Logout
            </button>
          )}
        </div>
      </div>
    </nav>
  );
}
