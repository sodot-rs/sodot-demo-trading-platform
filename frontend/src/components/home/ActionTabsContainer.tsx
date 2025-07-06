"use client";

import React, { useEffect, useState } from "react";
import BuySellPanel from "./BuySellTab";
// import DepositPanel from "./DepositTab";
import ExecuteStrategyTab from "./ExecuteStrategyTab";
import { useTutorial } from "@/components/context/TutorialContext";

enum TabIdEnum {
  BuySell = "buySell",
  Deposit = "deposit",
  Strategy = "strategy",
}

type TabId = TabIdEnum.BuySell | TabIdEnum.Deposit | TabIdEnum.Strategy;

export default function ActionTabsContainer({
  connectionId,
}: {
  connectionId?: string | null;
}) {
  const [activeTab, setActiveTab] = useState<TabId>(TabIdEnum.BuySell);
  const { isTutorialMode, currentStep, currentStepObject } = useTutorial();

  const baseTabs = [
    { id: TabIdEnum.BuySell, label: "Buy / Sell" },
    // { id: TabIdEnum.Deposit, label: 'Deposit' },
  ];

  const tabs: { id: TabId; label: string }[] = connectionId
    ? [...baseTabs, { id: TabIdEnum.Strategy, label: "Execute Strategy" }]
    : baseTabs;

  useEffect(() => {
    if (!isTutorialMode) return;
    if (!currentStepObject?.elementId) return;

    const elementIdToTab: Record<string, TabId> = {
      "tabpanel-buySell": TabIdEnum.BuySell,
      "tabpanel-strategy": TabIdEnum.Strategy,
    };
    const tabForStep = elementIdToTab[currentStepObject.elementId];
    if (tabForStep && tabForStep !== activeTab) {
      setActiveTab(tabForStep);
    }
  }, [isTutorialMode, currentStep, currentStepObject, activeTab]);

  return (
    <div className="w-full max-w-lg mx-auto mt-6">
      <div className="flex border-b border-gray-700 border-opacity-50">
        {tabs.map((tab) => (
          <button
            key={tab.id}
            onClick={() => setActiveTab(tab.id)}
            className={`
              relative px-4 py-3 text-sm sm:text-base font-medium focus:outline-none
              transition-colors duration-150 ease-in-out mr-2 sm:mr-4
              ${activeTab === tab.id ? "text-blue-500" : "text-gray-400"}
              ${activeTab !== tab.id ? "hover:text-gray-200" : ""}
              focus-visible:ring-2 focus-visible:ring-blue-500 focus-visible:ring-offset-2 focus-visible:ring-offset-gray-900 rounded-t-sm
            `}
            role="tab"
            aria-selected={activeTab === tab.id}
            aria-controls={`tabpanel-${tab.id}`}
          >
            {tab.label}
            {activeTab === tab.id && (
              <span
                className="absolute bottom-[-1px] left-0 w-full h-[2px] bg-blue-500 rounded-full"
                aria-hidden="true"
              ></span>
            )}
          </button>
        ))}
      </div>

      <div className="mt-4 sm:mt-6 min-h-[200px]">
        <div
          id="tabpanel-buySell"
          role="tabpanel"
          aria-labelledby="tab-buySell"
          hidden={activeTab !== TabIdEnum.BuySell}
          className="p-1"
        >
          <BuySellPanel />
        </div>
        {/* <div
          id="tabpanel-deposit"
          role="tabpanel"
          aria-labelledby="tab-deposit"
          hidden={activeTab !== TabIdEnum.Deposit}
          className="p-1"
        >
          <DepositPanel />
        </div> */}
        <div
          id="tabpanel-strategy"
          role="tabpanel"
          aria-labelledby="tab-strategy"
          hidden={activeTab !== TabIdEnum.Strategy}
          className="p-1"
        >
          <ExecuteStrategyTab />
        </div>
      </div>
    </div>
  );
}
