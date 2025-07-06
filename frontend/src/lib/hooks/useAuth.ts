"use client";

import { useState, useEffect, useCallback } from "react";
import Cookies from "js-cookie";
import { API_KEY_ID_COOKIE_KEY, CONNECTION_ID_COOKIE_KEY } from "../constants";
import { fetchUserBalance, wsDisconnect } from "../api";
import { BalanceData } from "../types";
import { useRouter } from "next/navigation";
import { isSessionClosedError } from "../utils";

export function useAuth() {
  const [apiKeyId, setApiKeyId] = useState<string | null>(null);
  const [connectionId, setConnectionId] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [userBalance, setUserBalance] = useState<BalanceData | null>(null);
  const [isUserBalanceLoading, setIsUserBalanceLoading] = useState(false);
  const [sessionTimedOut, setSessionTimedOut] = useState(false);

  const router = useRouter();

  useEffect(() => {
    const storedApiKeyId = Cookies.get(API_KEY_ID_COOKIE_KEY);
    setApiKeyId(storedApiKeyId ?? null);

    const storedConnectionId = Cookies.get(CONNECTION_ID_COOKIE_KEY);
    setConnectionId(storedConnectionId ?? null);
    setIsLoading(false);
  }, []);

  const saveApiKeyId = useCallback((newApiKeyId: string) => {
    if (!newApiKeyId) {
      return;
    }

    Cookies.set(API_KEY_ID_COOKIE_KEY, newApiKeyId, { expires: 7, path: "/" });
    setApiKeyId(newApiKeyId);
  }, []);

  const clearApiKeyId = useCallback(() => {
    Cookies.remove(API_KEY_ID_COOKIE_KEY, { path: "/" });
    setApiKeyId(null);
  }, []);

  const saveConnectionId = useCallback((newConnectionId: string) => {
    if (!newConnectionId) {
      return;
    }

    Cookies.set(CONNECTION_ID_COOKIE_KEY, newConnectionId, {
      expires: 7,
      path: "/",
    });
    setConnectionId(newConnectionId);
  }, []);

  const clearConnectionId = useCallback(() => {
    Cookies.remove(CONNECTION_ID_COOKIE_KEY, { path: "/" });
    setConnectionId(null);
  }, []);

  const getUserBalance = useCallback(async () => {
    if (!apiKeyId && !connectionId) {
      console.warn(
        "No API key or connection ID provided for fetching balance."
      );
      setUserBalance(null);
      return;
    }
    setIsUserBalanceLoading(true);
    try {
      const response = await fetchUserBalance(apiKeyId, connectionId);
      setUserBalance(response);
      setIsUserBalanceLoading(false);
    } catch (error) {
      if (isSessionClosedError(error)) {
        setSessionTimedOut(true);
      } else {
        setIsUserBalanceLoading(false);
      }
    }
  }, [apiKeyId, connectionId]);

  const logout = useCallback(() => {
    if (connectionId) {
      wsDisconnect(connectionId);
    }
    clearApiKeyId();
    clearConnectionId();

    router.push("/");
  }, [clearApiKeyId, clearConnectionId, connectionId, router]);

  return {
    apiKeyId,
    saveApiKeyId,
    clearApiKeyId,
    connectionId,
    saveConnectionId,
    clearConnectionId,
    isLoading,
    getUserBalance,
    userBalance,
    isUserBalanceLoading,
    logout,
    sessionTimedOut,
    setSessionTimedOut,
  };
}
