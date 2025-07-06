"use client";

import React, { useEffect, useMemo, useRef } from "react";
import { usePathname } from "next/navigation";
import TutorialOverlay, {
  TutorialStep,
} from "@/components/shared/TutorialOverlay";
import { useTutorial } from "../context/TutorialContext";
import { useAuthContext } from "../context/AuthContext";

export const landingSteps: TutorialStep[] = [
  {
    title: "Before you start",
    description: (
      <>
        Make sure you have a Binance Testnet HMAC SHA256 API key. If you
        don&apos;t have one, you can generate one by following the instructions{" "}
        <a
          href="https://www.binance.com/en/support/faq/detail/ab78f9a1b8824cf0a106b4229c76496d"
          target="_blank"
          rel="noopener noreferrer"
          className="text-blue-500 underline hover:text-blue-700"
        >
          here
        </a>
        .
      </>
    ),
    elementId: "import-input-fields",
  },
  {
    title: "What Happens When You Click Import?",
    description: (
      <>
        When you click the <strong>Import</strong> button, the Sodot HMAC Key
        Sharing SDK will split your API key into 3 encrypted key shares. These
        are then imported into MPC signer nodes (Vertex nodes) in the
        background. This ensures your API key is never fully exposed.
        <br />
        Let&apos;s import your key!
      </>
    ),
    elementId: "import-button",
  },
  {
    title: "Ed25519 Key Generation",
    description: (
      <>
        Binance supports Ed25519 private-public keypairs. When generating a key,
        the MPC cluster in the backend generates an Ed25519 key in a sharded
        manner using MPC. The public key is then returned to the user and the
        user pastes it into the exchange to receive an API key.
      </>
    ),
    elementId: "generateKeyButton",
  },
];

export const homeStepsHmac: TutorialStep[] = [
  {
    title: "Fetching Your Balance",
    description: (
      <>
        When you fetch your balance, the Exchange API Vault securely signs the
        request in the background without exposing your API keys to the trading
        machine. This ensures that your sensitive keys remain protected at all
        times.
      </>
    ),
    elementId: "balance-display",
  },
  {
    title: "How It Works",
    description: (
      <>
        The Exchange API Vault is built on top of the Vertex MPC cluster, a
        distributed key management system that utilizes MPC and secure enclaves
        to securely store and manage sensitive keys.
      </>
    ),
    elementId: "balance-display",
  },
  {
    title: "Let\u0027s try it out!",
    description: (
      <>
        Try selling over 0.5 BTC and see how policies are enforced by the
        Exchange API Vault.
        <br />
        These policies evaluate requests against predefined programmable rules
        to ensure illicit transfers/trades are blocked before they ever reach
        the exchange.
      </>
    ),
    elementId: "tabpanel-buySell",
  },
];

export const homeStepsEd22519: TutorialStep[] = [
  {
    title: "Fetching Your Balance",
    description: (
      <>
        When you fetch your balance, the Exchange API Vault securely signs the
        request in the background without exposing your API keys to the trading
        machine. This ensures that your sensitive keys remain protected at all
        times.
      </>
    ),
    elementId: "balance-display",
  },
  {
    title: "How It Works",
    description: (
      <>
        The Exchange API Vault is built on top of the Vertex MPC cluster, a
        distributed key management system that utilizes MPC and secure enclaves
        to securely store and manage sensitive keys.
      </>
    ),
    elementId: "balance-display",
  },
  {
    title: "No Added Latency",
    description: (
      <>
        {" "}
        When using a Websocket/FIX connection for trading, there is no added
        latency at all.
        <br />
        Click <b>Execute Trading Strategy</b> to check it out yourself!{" "}
      </>
    ),
    elementId: "tabpanel-strategy",
    position: {
      top: "50%",
      left: "50%",
    },
  },
];

export default function AppTutorialOverlay() {
  const pathname = usePathname();
  const { isTutorialMode, currentStep, goToStep } = useTutorial();
  const { apiKeyId, connectionId } = useAuthContext();

  const homeSteps = useMemo(() => {
    if (connectionId) return homeStepsEd22519;
    return homeStepsHmac;
  }, [apiKeyId, connectionId]);

  const allSteps = [...landingSteps, ...homeSteps];
  const landingCount = landingSteps.length;
  const startAt = pathname.startsWith("/home") ? landingCount : 0;

  const prevPath = useRef(pathname);
  useEffect(() => {
    if (!isTutorialMode) {
      prevPath.current = pathname;
      return;
    }
    if (prevPath.current !== pathname) {
      goToStep(startAt);
    }
    prevPath.current = pathname;
  }, [isTutorialMode, pathname, startAt, goToStep]);

  const pageSteps = pathname.startsWith("/home") ? homeSteps : landingSteps;
  const localStep = currentStep - startAt;
  if (
    !isTutorialMode ||
    pageSteps.length === 0 ||
    localStep < 0 ||
    localStep >= pageSteps.length
  ) {
    return null;
  }
  const isGlobalLast = currentStep === allSteps.length - 1;

  return (
    <TutorialOverlay
      tutorialSteps={pageSteps}
      showOnlyStep={localStep}
      showFinishButton={isGlobalLast}
      minStep={0}
    />
  );
}
