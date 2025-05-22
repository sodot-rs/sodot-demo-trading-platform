'use client';

import React, { useState, useEffect, useCallback } from 'react';
import { fetchDepositAddress } from '@/lib/api';
import LoadingSpinner from '@/components/shared/LoadingSpinner';
import { useAuthContext } from '../context/AuthContext';

type Currency = 'ETH' | 'BTC' | 'USDC';
type Network = string;

const networkOptions: Record<Currency, Network[]> = {
    ETH: ['Ethereum (ERC20)', 'Arbitrum', 'Optimism'],
    BTC: ['Bitcoin', 'Lightning'],
    USDC: ['Ethereum (ERC20)', 'Polygon', 'Solana', 'Arbitrum'],
};
const currencies = Object.keys(networkOptions) as Currency[];

const selectClasses = `
  w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-md
  focus:outline-none focus:ring-2 focus:ring-blue-500 text-white
  disabled:opacity-50 appearance-none`;

export default function DepositPanel() {
    const { apiKeyId } = useAuthContext();

    const [selectedCurrency, setSelectedCurrency] = useState<Currency>(currencies[0]);
    const [availableNetworks, setAvailableNetworks] = useState<Network[]>(networkOptions[currencies[0]]);
    const [selectedNetwork, setSelectedNetwork] = useState<Network>(networkOptions[currencies[0]][0]);

    const [depositAddress, setDepositAddress] = useState<string | null>(null);
    const [isAddressLoading, setIsAddressLoading] = useState(false);
    const [addressError, setAddressError] = useState<string | null>(null);

    const [copied, setCopied] = useState(false);

    const handleCurrencyChange = (e: React.ChangeEvent<HTMLSelectElement>) => {
        const newCurrency = e.target.value as Currency;
        setSelectedCurrency(newCurrency);
        const newNetworks = networkOptions[newCurrency] || [];
        setAvailableNetworks(newNetworks);
        setSelectedNetwork(newNetworks[0] || '');
        setDepositAddress(null);
        setAddressError(null);
        setCopied(false);
    };

    const handleNetworkChange = (e: React.ChangeEvent<HTMLSelectElement>) => {
        setSelectedNetwork(e.target.value);
        setDepositAddress(null);
        setAddressError(null);
        setCopied(false);
    };

    useEffect(() => {
        if (apiKeyId && selectedCurrency && selectedNetwork) {
            const fetchAddress = async () => {
                setIsAddressLoading(true);
                setAddressError(null);
                setDepositAddress(null);
                setCopied(false);

                try {
                    const result = await fetchDepositAddress(apiKeyId, selectedCurrency, selectedNetwork);
                    setDepositAddress(result.address);
                } catch (error: any) {
                    setAddressError(error.message || "Failed to fetch deposit address.");
                } finally {
                    setIsAddressLoading(false);
                }
            };
            fetchAddress();
        } else {
            setDepositAddress(null);
            setAddressError(null);
        }
    }, [apiKeyId, selectedCurrency, selectedNetwork]);

    const handleCopy = useCallback(() => {
        if (depositAddress) {
            navigator.clipboard.writeText(depositAddress).then(() => {
                setCopied(true);
                setTimeout(() => setCopied(false), 2500);
            }, (err) => {
                console.error('Failed to copy: ', err);
            });
        }
    }, [depositAddress]);

    return (
        <div className="w-full">

            <div className="bg-gray-800 p-4 sm:p-6 rounded-md border border-gray-600 space-y-4 shadow-lg">

                <h3 className="text-lg font-semibold text-indigo-400 mb-4">Deposit Funds</h3>

                <p className="text-sm text-gray-400">
                    Select the currency and network to generate your unique deposit address.
                </p>

                <div>
                    <label htmlFor="deposit-currency" className="block text-sm font-medium text-gray-300 mb-1">Currency</label>
                    <select
                        id="deposit-currency"
                        name="deposit-currency"
                        value={selectedCurrency}
                        onChange={handleCurrencyChange}
                        disabled={!apiKeyId || isAddressLoading}
                        className={selectClasses}
                    >
                        {currencies.map(curr => (
                            <option key={curr} value={curr}>{curr}</option>
                        ))}
                    </select>
                </div>

                <div>
                    <label htmlFor="deposit-network" className="block text-sm font-medium text-gray-300 mb-1">Network</label>
                    <select
                        id="deposit-network"
                        name="deposit-network"
                        value={selectedNetwork}
                        onChange={handleNetworkChange}
                        disabled={!apiKeyId || availableNetworks.length === 0 || isAddressLoading}
                        className={selectClasses}
                    >
                        {availableNetworks.length === 0 && <option>Select currency first</option>}
                        {availableNetworks.map(net => (
                            <option key={net} value={net}>{net}</option>
                        ))}
                    </select>
                </div>

                <div className="pt-4 space-y-3 min-h-[150px]">
                    {isAddressLoading && (
                        <div className="flex items-center justify-center text-gray-400 pt-4">
                            <LoadingSpinner />
                            <span className="ml-2">Generating address...</span>
                        </div>
                    )}

                    {addressError && !isAddressLoading && (
                        <p className="text-red-500 text-sm text-center pt-4">{addressError}</p>
                    )}

                    {depositAddress && !isAddressLoading && !addressError && (
                        <div className="p-3 bg-gray-700 rounded space-y-2 border border-gray-600">
                            <p className="text-sm font-medium text-gray-200">Your unique deposit address:</p>
                            <div className="flex items-center space-x-2">
                                <p className="font-mono text-green-400 break-all flex-1 text-sm sm:text-base">
                                    {depositAddress}
                                </p>
                                <button
                                    onClick={handleCopy}
                                    className={`px-3 py-1 text-xs rounded ${copied ? 'bg-green-600' : 'bg-blue-600 hover:bg-blue-700'} text-white transition-colors`}
                                    title="Copy address"
                                >
                                    {copied ? 'Copied!' : 'Copy'}
                                </button>
                            </div>
                            <p className="text-xs text-gray-400 mt-1 pt-2 border-t border-gray-600">
                                <strong className="font-semibold text-yellow-400">Important:</strong> Only send{' '}
                                <strong className="text-gray-200">{selectedCurrency}</strong>{' '}
                                using the{' '}
                                <strong className="text-gray-200">{selectedNetwork}</strong>{' '}
                                network to this specific address. Sending other assets or using a different network may result in permanent loss of funds.
                            </p>
                        </div>
                    )}

                    {!depositAddress && !isAddressLoading && !addressError && apiKeyId && (
                        <p className="text-center text-gray-500 text-sm pt-4">
                            Select currency and network to view your deposit address.
                        </p>
                    )}
                </div>

                {!apiKeyId && (
                    <p className="text-center text-yellow-500 text-sm">
                        Please import your API key first to generate a deposit address.
                    </p>
                )}

            </div>
        </div>
    );
}