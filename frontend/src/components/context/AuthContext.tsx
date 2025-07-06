"use client";

import React, { createContext, useContext } from "react";
import { useAuth } from "@/lib/hooks/useAuth";
import { BalanceData } from "@/lib/types";

interface AuthContextType {
  apiKeyId: string | null;
  saveApiKeyId: (id: string) => void;
  clearApiKeyId: () => void;
  saveConnectionId: (connectionId: string) => void;
  connectionId: string | null;
  clearConnectionId: () => void;
  isLoading: boolean;
  getUserBalance: (
    params: { apiKeyId: string } | { connectionId: string }
  ) => Promise<void>;
  userBalance: BalanceData | null;
  isUserBalanceLoading: boolean;
  logout: () => void;
  sessionTimedOut: boolean;
  setSessionTimedOut: (timedOut: boolean) => void;
}

const AuthContext = createContext<AuthContextType | undefined>(undefined);

export const AuthProvider = ({ children }: { children: React.ReactNode }) => {
  const auth = useAuth();

  return <AuthContext.Provider value={auth}>{children}</AuthContext.Provider>;
};

export const useAuthContext = () => {
  const context = useContext(AuthContext);
  if (context === undefined) {
    throw new Error("useAuthContext must be used within an AuthProvider");
  }
  return context;
};
