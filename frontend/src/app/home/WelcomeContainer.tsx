"use client";

import React, { Suspense, useEffect } from "react";
import { useAuthContext } from "@/components/context/AuthContext";
import BalanceDisplay from "@/components/home/BalanceDisplay";
import ActionTabsContainer from "@/components/home/ActionTabsContainer";
import LoadingSpinner from "@/components/shared/LoadingSpinner";

export default function WelcomeContainer({
  apiKeyId,
  connectionId,
}: {
  apiKeyId?: string;
  connectionId?: string;
}) {
  const { userBalance, isUserBalanceLoading, getUserBalance } =
    useAuthContext();

  useEffect(() => {
    if (apiKeyId) {
      getUserBalance({ apiKeyId });
    } else if (connectionId) {
      getUserBalance({ connectionId });
    }
  }, [apiKeyId, connectionId, getUserBalance]);

  const TabsLoadingFallback = (
    <div className="w-full max-w-lg mx-auto mt-6 min-h-[250px] flex items-center justify-center">
      <LoadingSpinner />
    </div>
  );

  return (
    <div className="items-center pt-16 flex flex-col w-full gap-6 sm:gap-8">
      <BalanceDisplay
        initialBalanceData={userBalance}
        isLoading={isUserBalanceLoading}
      />
      <Suspense fallback={TabsLoadingFallback}>
        <ActionTabsContainer connectionId={connectionId} />
      </Suspense>
    </div>
  );
}
