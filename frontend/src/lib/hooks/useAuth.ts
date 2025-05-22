'use client';

import { useState, useEffect, useCallback } from 'react';
import Cookies from 'js-cookie';
import { API_KEY_ID_COOKIE_KEY } from '../constants';
import { fetchUserBalance } from '../api';
import { BalanceData } from '../types';

export function useAuth() {
  const [apiKeyId, setApiKeyId] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [userBalance, setUserBalance] = useState<BalanceData | null>(null);
  const [isUserBalanceLoading, setIsUserBalanceLoading] = useState(false);

  useEffect(() => {
    const storedApiKeyId = Cookies.get(API_KEY_ID_COOKIE_KEY);
    setApiKeyId(storedApiKeyId ?? null);
    setIsLoading(false);
  }, []);

  const saveApiKeyId = useCallback((newApiKeyId: string) => {
    if (!newApiKeyId) {
        return;
    }
    
    Cookies.set(API_KEY_ID_COOKIE_KEY, newApiKeyId, {expires: 7, path: '/'});
    setApiKeyId(newApiKeyId);
  }, []);

  const clearApiKeyId = useCallback(() => {
    Cookies.remove(API_KEY_ID_COOKIE_KEY, { path: '/' });
    setApiKeyId(null);
  }, []);

  const getUserBalance = useCallback(async () => {
    if (!apiKeyId) {
      setUserBalance(null);
      return;
    }
    setIsUserBalanceLoading(true);
    try {
      const response = await fetchUserBalance(apiKeyId);
      setUserBalance(response);
      setIsUserBalanceLoading(false);
    } catch (error) {
      console.error('Error fetching user balance:', error);
      setIsUserBalanceLoading(false);
    }
  }, [apiKeyId]);

  return { apiKeyId, saveApiKeyId, clearApiKeyId, isLoading, getUserBalance, userBalance, isUserBalanceLoading };
};