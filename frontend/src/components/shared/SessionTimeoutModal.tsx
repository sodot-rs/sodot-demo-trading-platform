import React from "react";
import { useAuthContext } from "../context/AuthContext";

export default function SessionTimeoutModal({ open }: { open: boolean }) {
  const { logout, setSessionTimedOut } = useAuthContext();
  function handleLogout() {
    logout();
    setSessionTimedOut(false);
  }
  if (!open) return null;
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-blurred bg-opacity-40 backdrop-blur">
      <div className="bg-white rounded-lg shadow-lg p-8 max-w-sm w-full text-center">
        <h2 className="text-xl font-bold text-red-600 mb-4">
          Session Timed Out
        </h2>
        <p className="text-gray-700 mb-6">
          Your session has expired. Please log out, and log in again to
          continue.
        </p>
        <button
          onClick={handleLogout}
          className="px-6 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded font-semibold"
        >
          Logout
        </button>
      </div>
    </div>
  );
}
