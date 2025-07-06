"use client";

import React, { useState } from "react";
import { useAuthContext } from "../context/AuthContext";
import { executeTradingStrategy } from "@/lib/api";
import LoadingSpinner from "@/components/shared/LoadingSpinner";
import ErrorDisplay from "@/components/shared/ErrorDisplay";
import { formatDateTime, isSessionClosedError } from "@/lib/utils";

export default function ExecuteStrategyTab() {
  const { connectionId, setSessionTimedOut } = useAuthContext();
  const [isLoading, setIsLoading] = useState(false);
  const [results, setResults] = useState<any[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  const handleExecute = async () => {
    setIsLoading(true);
    setError(null);
    setResults(null);
    try {
      if (!connectionId) {
        setError("No connection ID found. Please log in first.");
        setIsLoading(false);
        return;
      }
      const response = await executeTradingStrategy(connectionId);
      if (response.success) {
        setResults(response.results || []);
      } else {
        if (isSessionClosedError(response.error)) {
          setSessionTimedOut(true);
          setError("Session closed. Please log in again.");
        } else {
          setError(response.error || "Strategy execution failed.");
        }
      }
    } catch (e: any) {
      if (isSessionClosedError(e.message)) {
        setSessionTimedOut(true);
        setError("Session closed. Please log in again.");
      } else {
        setError(e.message || "An unexpected error occurred.");
      }
    }
    setIsLoading(false);
  };

  return (
    <div className="w-full">
      <div
        className={`
          bg-gray-800 p-4 sm:p-6 rounded-md
          border border-gray-600 relative
        `}
      >
        <h3 className="text-lg font-semibold mb-4 text-blue-400">
          Execute Trading Strategy
        </h3>
        <button
          onClick={handleExecute}
          disabled={isLoading || !connectionId}
          className={`
            w-full px-4 py-2 rounded-md text-white font-medium
            transition duration-150 ease-in-out
            focus:outline-none focus:ring-2 focus:ring-offset-2
            focus:ring-offset-gray-800 flex items-center justify-center
            disabled:opacity-60 disabled:cursor-not-allowed
            bg-blue-600 hover:bg-blue-700 focus:ring-blue-500
          `}
        >
          {isLoading ? <LoadingSpinner /> : "Execute Trading Strategy"}
        </button>
        <div className="mt-6 space-y-4">
          {results && (
            <div className="border border-blue-500/50 bg-blue-900/30 text-blue-200 p-3 rounded-md text-sm shadow-md">
              <div className="font-semibold mb-2">Results:</div>
              {results.map((order, idx) => (
                <div
                  key={order.orderId || idx}
                  className="mb-2 p-2 rounded bg-blue-950/40"
                >
                  <div>
                    <span className="font-semibold">Side:</span>
                    {order.side}
                  </div>
                  <div>
                    <span className="font-semibold">Status: </span>
                    {order.status}
                  </div>
                  <div>
                    <span className="font-semibold">Amount: </span>
                    {order.executedQty}
                  </div>
                  <div>
                    <span className="font-semibold">Execution Time: </span>
                    {order.executionTime
                      ? formatDateTime(order.executionTime)
                      : "N/A"}
                  </div>
                </div>
              ))}
            </div>
          )}
          {error && <ErrorDisplay message={error} />}
        </div>
      </div>
    </div>
  );
}
