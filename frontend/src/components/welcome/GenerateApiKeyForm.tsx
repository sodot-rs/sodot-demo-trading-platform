"use client";

import React, { useState } from "react";
import { generateEd25519Key, wsLogin } from "@/lib/api";
import LoadingSpinner from "@/components/shared/LoadingSpinner";
import ErrorDisplay from "../shared/ErrorDisplay";
import FormInput from "../shared/FormInput";
import { useAuthContext } from "../context/AuthContext";
import { useRouter } from "next/navigation";

export default function GenerateApiKeyForm() {
  const { saveConnectionId } = useAuthContext();
  const [isGenerating, setIsGenerating] = useState(false);
  const [publicKey, setPublicKey] = useState<string | null>(null);
  const [keyName, setKeyName] = useState<string>("");
  const [showModal, setShowModal] = useState(false);
  const [apiKey, setApiKey] = useState<string>("");
  const [error, setError] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [copied, setCopied] = useState(false);
  const [success, setSuccess] = useState<string | null>(null);
  const router = useRouter();

  async function handleGenerateKey() {
    setIsGenerating(true);
    setError(null);
    setSuccess(null);
    try {
      const result = await generateEd25519Key();
      if ("error" in result) {
        setError(result.error);
      } else {
        setPublicKey(result.publicKeyPem);
        setKeyName(result.keyName);
        setShowModal(true);
      }
    } catch (e: any) {
      setError("Failed to generate key: " + e);
    } finally {
      setIsGenerating(false);
    }
  }

  function handleCopy() {
    if (publicKey) {
      navigator.clipboard.writeText(publicKey);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    }
  }

  async function handleSubmit(e: React.FormEvent<HTMLFormElement>) {
    e.preventDefault();
    setIsLoading(true);
    setError(null);
    setSuccess(null);

    try {
      const result = await wsLogin(apiKey, keyName);

      if (result.error) {
        setError(result.error);
      } else if (result.connectionId) {
        saveConnectionId(result.connectionId);
        setSuccess("API key imported successfully!");
        router.push("/home");
      }
    } catch (e: any) {
      console.error("Error importing API key:", e);
      setError("Failed to import API key.");
    } finally {
      setIsLoading(false);
    }
  }

  return (
    <form className="w-full max-w-md space-y-4" onSubmit={handleSubmit}>
      <h2 className="text-xl font-semibold text-center mb-2">
        Generate Your Exchange API Key (Ed25519)
      </h2>
      <button
        id="generateKeyButton"
        type="button"
        onClick={handleGenerateKey}
        disabled={isGenerating}
        className="w-full px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded-md text-white font-medium focus:outline-none focus:ring-2 focus:ring-blue-500 focus:ring-offset-2 focus:ring-offset-gray-900 disabled:opacity-50 disabled:cursor-not-allowed flex items-center justify-center"
      >
        {isGenerating ? <LoadingSpinner /> : "Generate Key"}
      </button>

      {showModal && publicKey && (
        <div className="fixed inset-0 z-50 flex items-center justify-center backdrop-blur">
          <div className="bg-white rounded-lg shadow-lg p-6 max-w-lg w-full relative">
            <h3 className="text-lg font-semibold mb-2 text-gray-900">
              Public Key (PEM)
            </h3>
            <h6>
              Register this public key on the exchange, the exchange will then
              provide you with an API key, input the API key in the designated
              input.
            </h6>
            <pre className="bg-gray-100 p-2 rounded text-xs overflow-x-auto mb-2 text-gray-800">
              {publicKey}
            </pre>
            <button
              type="button"
              onClick={handleCopy}
              className="px-3 py-1 bg-blue-600 hover:bg-blue-700 text-white rounded mr-2"
            >
              {copied ? "Copied!" : "Copy"}
            </button>
            <button
              type="button"
              onClick={() => setShowModal(false)}
              className="px-3 py-1 bg-gray-300 hover:bg-gray-400 text-gray-800 rounded"
            >
              Close
            </button>
          </div>
        </div>
      )}
      <FormInput
        value={apiKey}
        onChange={(e) => setApiKey(e.target.value)}
        placeholder="Enter your API key"
        name="apiKey"
        id="websocketApiKey"
        label="API Key"
        required={true}
        disabled={!publicKey || showModal || isLoading}
        tooltip={
          !publicKey || showModal
            ? "Generate a public key first to enable this field."
            : undefined
        }
      />
      <button
        type="submit"
        disabled={!apiKey || isLoading}
        className="w-full px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded-md text-white font-medium focus:outline-none focus:ring-2 focus:ring-blue-500 focus:ring-offset-2 focus:ring-offset-gray-900 disabled:opacity-50 disabled:cursor-not-allowed flex items-center justify-center"
      >
        {isLoading ? <LoadingSpinner /> : "Submit"}
      </button>
      {error && <ErrorDisplay message={error} mode="light" />}
      {success && (
        <div className="text-green-600 text-center font-medium">{success}</div>
      )}
    </form>
  );
}
