"use client";

import { BalanceData } from "@/lib/types";
import React from "react";
import { Card } from "../shared/Card";
import LoadingSpinner from "../shared/LoadingSpinner";

interface BalanceDisplayProps {
  initialBalanceData: BalanceData | null;
  isLoading: boolean;
}

export default function BalanceDisplay({
  initialBalanceData,
  isLoading,
}: BalanceDisplayProps) {
  const renderContent = () => {
    if (initialBalanceData !== null) {
      const formatter = new Intl.NumberFormat("en-US", {
        style: "currency",
        currency: initialBalanceData.amount_currency || "USDT",
        minimumFractionDigits: 2,
        maximumFractionDigits: 2,
      });
      const detailedKeys = Object.entries(initialBalanceData.detailed);
      return (
        <div>
          <p className="text-4xl font-bold text-green-400">
            {formatter.format(initialBalanceData.total_amount)}
          </p>
          <div className="mt-5 pt-3 border-t border-gray-200 w-full text-sm text-left">
            <ul className="space-y-1 max-h-32 overflow-y-auto pr-2">
              {detailedKeys
                .sort(([currencyA], [currencyB]) =>
                  currencyA.localeCompare(currencyB)
                )
                .map(([currency, amount]) => {
                  const amountFormatter = new Intl.NumberFormat("en-US", {
                    minimumFractionDigits: String(currency) === "USDT" ? 2 : 4,
                    maximumFractionDigits: 5,
                  });
                  const formattedAmount = amountFormatter.format(amount);
                  return (
                    <li
                      key={currency}
                      className="flex justify-between items-center text-gray-700 py-1 px-2 rounded hover:bg-gray-100"
                    >
                      <span className="font-medium">{currency}</span>
                      <span className="font-mono text-gray-800">
                        {formattedAmount}
                      </span>
                    </li>
                  );
                })}
            </ul>
          </div>
        </div>
      );
    }
    return <p className="text-gray-500">Balance not available.</p>;
  };

  return (
    <Card
      className="min-h-[200px] flex flex-col items-center justify-center"
      id="balance-display"
    >
      <h2 className="text-xl font-semibold text-gray-500 mb-2">
        Total Balance
      </h2>
      {isLoading ? (
        <LoadingSpinner />
      ) : (
        <div className="min-h-[60px] flex items-center justify-center">
          {renderContent()}
        </div>
      )}
    </Card>
  );
}
