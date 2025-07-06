"use client";

import React, { useState, useEffect, useMemo, useCallback } from "react";
import ErrorDisplay from "@/components/shared/ErrorDisplay";
import LoadingSpinner from "@/components/shared/LoadingSpinner";
import { useAuthContext } from "../context/AuthContext";
import {
  executeBuyOrder,
  executeSellOrder,
  fetchConversionRatio,
  ApiError,
} from "@/lib/api";
import { debounce } from "lodash";
import { isSessionClosedError } from "@/lib/utils";

enum Order {
  Buy = "buy",
  Sell = "sell",
}
type Mode = Order;

const BUY_PAIR = { spend: "USDT", receive: "BTC" };
const SELL_PAIR = { spend: "BTC", receive: "USDT" };

const contentBg = "bg-gray-800";
const activeTabBg = contentBg;
const inactiveTabBg = "bg-gray-700";
const activeTextColor = "text-white font-semibold";
const inactiveTextColor = "text-gray-400";
const hoverInactiveTextColor = "hover:text-gray-200";
const tabBorderStyle = "border-gray-600";

function humanizeType(raw: string): string {
  return raw
    .split(/[_\s]+/)
    .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
    .join(" ");
}

interface TabButtonProps {
  label: string;
  targetMode: Mode;
  currentMode: Mode;
  onClick: (mode: Mode) => void;
  activeTabBg: string;
  inactiveTabBg: string;
  activeTextColor: string;
  inactiveTextColor: string;
  hoverInactiveTextColor: string;
  tabBorderStyle: string;
}

function TabButton({
  label,
  targetMode,
  currentMode,
  onClick,
  activeTabBg,
  inactiveTabBg,
  activeTextColor,
  inactiveTextColor,
  hoverInactiveTextColor,
  tabBorderStyle,
}: TabButtonProps) {
  const isActive = currentMode === targetMode;
  let negativeMarginClass = "";
  if (targetMode === Order.Buy && currentMode === Order.Sell) {
    negativeMarginClass = "mr-[-1px]";
  } else if (targetMode === Order.Sell && currentMode === Order.Buy) {
    negativeMarginClass = "ml-[-1px]";
  }
  const className = `
    flex-1 text-center px-5 py-2 rounded-t-md text-sm sm:text-base
    focus:outline-none transition-colors duration-150 ease-in-out
    border-l border-t border-r border-b ${tabBorderStyle}
    ${
      isActive
        ? `${activeTabBg} ${activeTextColor} border-b-transparent`
        : `${inactiveTabBg} ${inactiveTextColor} ${hoverInactiveTextColor}`
    }
    ${negativeMarginClass}
    focus-visible:ring-2 focus-visible:ring-blue-500 focus-visible:ring-offset-2
    focus-visible:ring-offset-gray-900 z-10 relative
  `;
  return (
    <button
      onClick={() => onClick(targetMode)}
      className={className}
      role="tab"
      aria-selected={isActive}
    >
      {label}
    </button>
  );
}

interface OrderFormSectionProps {
  mode: Order;
  spendCurrency: string;
  receiveCurrency: string;
  spendAmount: string;
  onSpendAmountChange: (value: string) => void;
  estimatedReceiveAmount: string;
  isLoading: boolean;
  isLoadingEstimate: boolean;
  title: string;
  titleColor: string;
  inputClasses: string;
  readOnlyInputClasses: string;
}

function OrderFormSection({
  mode,
  spendCurrency,
  receiveCurrency,
  spendAmount,
  onSpendAmountChange,
  estimatedReceiveAmount,
  isLoading,
  isLoadingEstimate,
  title,
  titleColor,
  inputClasses,
  readOnlyInputClasses,
}: OrderFormSectionProps) {
  const spendInputId = `${mode}-amount-${spendCurrency.toLowerCase()}`;
  const receiveInputId = `${mode}-receive-${receiveCurrency.toLowerCase()}`;

  return (
    <div key={`${mode}-form`}>
      <h3 className={`text-lg font-semibold mb-4 ${titleColor}`}>{title}</h3>
      <div className="space-y-4">
        <div>
          <label
            htmlFor={spendInputId}
            className="block text-sm font-medium text-gray-300 mb-1"
          >
            {mode === Order.Buy
              ? `Spend Amount (${spendCurrency})`
              : `Sell Amount (${spendCurrency})`}
          </label>
          <input
            type="number"
            id={spendInputId}
            className={inputClasses}
            value={spendAmount}
            onChange={(e) => onSpendAmountChange(e.target.value)}
            placeholder={
              isLoadingEstimate
                ? "Calculating..."
                : mode === Order.Buy
                ? "e.g., 100.00"
                : "e.g., 0.0015"
            }
            disabled={isLoading || isLoadingEstimate}
            required
            step="any"
          />
        </div>
        <div>
          <label
            htmlFor={receiveInputId}
            className="block text-sm font-medium text-gray-300 mb-1"
          >
            {`Estimated Receive (${receiveCurrency})`}
          </label>
          <input
            type="text"
            id={receiveInputId}
            className={readOnlyInputClasses}
            value={estimatedReceiveAmount}
            placeholder={
              isLoadingEstimate
                ? "Calculating..."
                : mode === Order.Buy
                ? "~ 0.0015"
                : "~ 100.00"
            }
            readOnly
            disabled={isLoading || isLoadingEstimate}
            aria-live="polite"
          />
        </div>
      </div>
    </div>
  );
}

export default function BuySellTab() {
  const { apiKeyId, getUserBalance, connectionId, setSessionTimedOut } =
    useAuthContext();

  const [mode, setMode] = useState<Mode>(Order.Buy);
  const [error, setError] = useState<ApiError | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [successMessage, setSuccessMessage] = useState<string | null>(null);
  const [buySpendAmount, setBuySpendAmount] = useState("");
  const [sellSpendAmount, setSellSpendAmount] = useState("");
  const [buyEstimate, setBuyEstimate] = useState("");
  const [sellEstimate, setSellEstimate] = useState("");
  const [isLoadingEstimate, setIsLoadingEstimate] = useState(false);

  const inputClasses = `
    w-full px-3 py-2 bg-gray-700 border ${tabBorderStyle}
    rounded-md focus:outline-none focus:ring-2 focus:ring-blue-500
    text-white placeholder-gray-500 disabled:opacity-50
  `;
  const readOnlyInputClasses = `${inputClasses} bg-gray-600 cursor-not-allowed`;

  const handleInputChange = useCallback(
    (setter: React.Dispatch<React.SetStateAction<string>>, value: string) => {
      setter(value);
      setError(null);
      setSuccessMessage(null);
    },
    []
  );

  const debouncedFetchEstimate = useMemo(
    () =>
      debounce(async (amountStr: string, currentMode: Mode) => {
        const amount = parseFloat(amountStr);
        if (isNaN(amount) || amount <= 0) {
          setBuyEstimate("");
          setSellEstimate("");
          return;
        }
        const { spend: spendCurrency, receive: receiveCurrency } =
          currentMode === Order.Buy ? BUY_PAIR : SELL_PAIR;

        setIsLoadingEstimate(true);
        try {
          const ratioData = await fetchConversionRatio(
            spendCurrency,
            receiveCurrency
          );
          const estimate = amount * ratioData.receive_ratio;
          const formatted = estimate.toLocaleString(undefined, {
            minimumFractionDigits: 2,
            maximumFractionDigits: Math.max(
              8,
              (estimate.toString().split(".")[1] || "").length
            ),
          });
          if (currentMode === Order.Buy) {
            setBuyEstimate(formatted);
          } else {
            setSellEstimate(formatted);
          }
        } catch (err: any) {
          const msg = err.err_msg || err.message || String(err);
          if (isSessionClosedError(msg)) {
            setSessionTimedOut(true);
            if (currentMode === Order.Buy) {
              setBuyEstimate("Session closed. Please log in again.");
            } else {
              setSellEstimate("Session closed. Please log in again.");
            }
          } else {
            if (currentMode === Order.Buy) {
              setBuyEstimate(`Error: ${msg}`);
            } else {
              setSellEstimate(`Error: ${msg}`);
            }
          }
        } finally {
          setIsLoadingEstimate(false);
        }
      }, 750),
    [setSessionTimedOut]
  );

  useEffect(() => {
    const amt = mode === Order.Buy ? buySpendAmount : sellSpendAmount;
    if (amt && !isNaN(parseFloat(amt))) {
      debouncedFetchEstimate(amt, mode);
    } else {
      setBuyEstimate("");
      setSellEstimate("");
      debouncedFetchEstimate.cancel();
    }
    return () => {
      debouncedFetchEstimate.cancel();
    };
  }, [buySpendAmount, sellSpendAmount, mode, debouncedFetchEstimate]);

  const handleOrder = async () => {
    setIsLoading(true);
    setError(null);
    setSuccessMessage(null);

    if (!apiKeyId && !connectionId) {
      setError({ err_msg: "Authentication error. Please log in again." });
      setIsLoading(false);
      return;
    }

    const currentPair = mode === Order.Buy ? BUY_PAIR : SELL_PAIR;
    const amountStr = mode === Order.Buy ? buySpendAmount : sellSpendAmount;
    const spendAmt = parseFloat(amountStr);
    if (isNaN(spendAmt) || spendAmt <= 0) {
      setError({ err_msg: "Please enter a valid positive amount." });
      setIsLoading(false);
      return;
    }

    try {
      const result = await (mode === Order.Buy
        ? executeBuyOrder
        : executeSellOrder)(
        apiKeyId,
        connectionId,
        spendAmt,
        currentPair.spend,
        currentPair.receive
      );

      if (result.success) {
        setSuccessMessage(result.message ?? "");
        setBuySpendAmount("");
        setSellSpendAmount("");
        setBuyEstimate("");
        setSellEstimate("");
        if (apiKeyId) {
          await getUserBalance({ apiKeyId });
        } else if (connectionId) {
          await getUserBalance({ connectionId });
        }
      } else {
        if (isSessionClosedError(result.message)) {
          setSessionTimedOut(true);
          setError({ err_msg: "Session closed. Please log in again." });
        } else {
          setError({
            err_msg: result.message ?? "An unknown error occurred.",
            err_type: result.title,
          });
        }
      }
    } catch (err: any) {
      if (isSessionClosedError(err.message)) {
        setSessionTimedOut(true);
        setError({ err_msg: "Session closed. Please log in again." });
      } else {
        setError({
          err_msg:
            err.err_msg || err.message || `An unexpected error occurred.`,
          err_type: err.err_type,
        });
      }
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <div className="w-full">
      <div className="flex">
        <TabButton
          label="Buy"
          targetMode={Order.Buy}
          currentMode={mode}
          onClick={(m) => {
            setMode(m);
            setBuySpendAmount("");
            setSellSpendAmount("");
            setBuyEstimate("");
            setSellEstimate("");
            setError(null);
            setSuccessMessage(null);
            debouncedFetchEstimate.cancel();
          }}
          activeTabBg={activeTabBg}
          inactiveTabBg={inactiveTabBg}
          activeTextColor={activeTextColor}
          inactiveTextColor={inactiveTextColor}
          hoverInactiveTextColor={hoverInactiveTextColor}
          tabBorderStyle={tabBorderStyle}
        />
        <TabButton
          label="Sell"
          targetMode={Order.Sell}
          currentMode={mode}
          onClick={(m) => {
            setMode(m);
            setBuySpendAmount("");
            setSellSpendAmount("");
            setBuyEstimate("");
            setSellEstimate("");
            setError(null);
            setSuccessMessage(null);
            debouncedFetchEstimate.cancel();
          }}
          activeTabBg={activeTabBg}
          inactiveTabBg={inactiveTabBg}
          activeTextColor={activeTextColor}
          inactiveTextColor={inactiveTextColor}
          hoverInactiveTextColor={hoverInactiveTextColor}
          tabBorderStyle={tabBorderStyle}
        />
      </div>

      <div
        className={`
          ${contentBg} p-4 sm:p-6 rounded-b-md
          border-l border-r border-b ${tabBorderStyle} relative top-[-1px]
        `}
      >
        {mode === Order.Buy ? (
          <OrderFormSection
            mode={Order.Buy}
            spendCurrency={BUY_PAIR.spend}
            receiveCurrency={BUY_PAIR.receive}
            spendAmount={buySpendAmount}
            onSpendAmountChange={(value) =>
              handleInputChange(setBuySpendAmount, value)
            }
            estimatedReceiveAmount={buyEstimate}
            isLoading={isLoading}
            isLoadingEstimate={isLoadingEstimate}
            title={`Buy ${BUY_PAIR.receive}`}
            titleColor="text-green-400"
            inputClasses={inputClasses}
            readOnlyInputClasses={readOnlyInputClasses}
          />
        ) : (
          <OrderFormSection
            mode={Order.Sell}
            spendCurrency={SELL_PAIR.spend}
            receiveCurrency={SELL_PAIR.receive}
            spendAmount={sellSpendAmount}
            onSpendAmountChange={(value) =>
              handleInputChange(setSellSpendAmount, value)
            }
            estimatedReceiveAmount={sellEstimate}
            isLoading={isLoading}
            isLoadingEstimate={isLoadingEstimate}
            title={`Sell ${SELL_PAIR.spend}`}
            titleColor="text-red-400"
            inputClasses={inputClasses}
            readOnlyInputClasses={readOnlyInputClasses}
          />
        )}

        <div className="mt-6 space-y-4">
          <button
            onClick={handleOrder}
            disabled={
              isLoading ||
              isLoadingEstimate ||
              (mode === Order.Buy
                ? !buySpendAmount || parseFloat(buySpendAmount) <= 0
                : !sellSpendAmount || parseFloat(sellSpendAmount) <= 0)
            }
            className={`
              w-full px-4 py-2 rounded-md text-white font-medium
              transition duration-150 ease-in-out
              focus:outline-none focus:ring-2 focus:ring-offset-2
              focus:ring-offset-gray-800 flex items-center justify-center
              disabled:opacity-60 disabled:cursor-not-allowed
              ${
                mode === Order.Buy
                  ? "bg-green-600 hover:bg-green-700 focus:ring-green-500"
                  : "bg-red-600 hover:bg-red-700 focus:ring-red-500"
              }
            `}
          >
            {isLoading ? (
              <LoadingSpinner />
            ) : mode === Order.Buy ? (
              "Place Buy Order"
            ) : (
              "Place Sell Order"
            )}
          </button>

          {successMessage && !isLoading && !error && (
            <div
              className="
                border border-green-500/50 bg-green-900/30 text-green-300
                p-3 rounded-md text-sm shadow-md text-center
              "
              role="status"
            >
              {successMessage}
            </div>
          )}

          {error && (
            <ErrorDisplay
              title={error.err_type ? humanizeType(error.err_type) : undefined}
              message={error.err_msg}
            />
          )}
        </div>
      </div>
    </div>
  );
}
