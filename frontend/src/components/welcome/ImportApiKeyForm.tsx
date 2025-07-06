"use client";

import React, { useState } from "react";
import { importApiKey, validateAndGenerateApiKeyId } from "@/lib/api";
import LoadingSpinner from "@/components/shared/LoadingSpinner";
import { splitHmacSha256KeyIntoShares } from "@sodot/sodot-hmac-key-sharing";
import { useRouter } from "next/navigation";
import { useAuthContext } from "../context/AuthContext";
import ErrorDisplay from "../shared/ErrorDisplay";
import FormInput from "../shared/FormInput";

interface SubmitButtonProps {
  isLoading: boolean;
  disabled: boolean;
}

export default function ImportApiKeyForm() {
  const [apiKey, setApiKey] = useState("");
  const [apiSecret, setApiSecret] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const { saveApiKeyId } = useAuthContext();
  const router = useRouter();

  async function importKeyAction(formData: FormData) {
    setError(null);
    const submittedApiKey = formData.get("apiKey") as string;

    if (!submittedApiKey) {
      setError("Please enter an API key.");
      return;
    }

    const result = await validateAndGenerateApiKeyId(
      submittedApiKey,
      apiSecret
    );

    if ("error" in result) {
      setError(result.error);
    } else {
      setError("An unexpected error occurred.");
    }
  }

  function SubmitButton({ isLoading, disabled }: SubmitButtonProps) {
    return (
      <button
        type="submit"
        disabled={isLoading || disabled}
        className="w-full px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded-md text-white font-medium focus:outline-none focus:ring-2 focus:ring-blue-500 focus:ring-offset-2 focus:ring-offset-gray-900 disabled:opacity-50 disabled:cursor-not-allowed flex items-center justify-center"
        aria-disabled={isLoading}
      >
        {isLoading ? <LoadingSpinner /> : "Import Key"}
      </button>
    );
  }

  async function handleSubmit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setIsLoading(true);
    setError(null);
    const apiSecretBytes = Uint8Array.from(apiSecret, (c) => c.charCodeAt(0));
    const splitApiSecret = splitHmacSha256KeyIntoShares(apiSecretBytes);
    const result = await importApiKey(apiKey, splitApiSecret);
    if ("error" in result) {
      setError(result.error);
      setIsLoading(false);
      return;
    }
    if ("apiKeyId" in result) {
      saveApiKeyId(result.apiKeyId);
    }
    setIsLoading(false);
    router.push("/home");
  }

  return (
    <form
      action={importKeyAction}
      onSubmit={handleSubmit}
      className="w-full max-w-md space-y-4"
    >
      <h2 className="text-xl font-semibold text-center">
        Import Your Exchange API Key (HMAC-SHA256)
      </h2>
      <div id="import-input-fields" className="space-y-4">
        <FormInput
          value={apiKey}
          onChange={(event) => setApiKey(event.target.value)}
          placeholder="Enter your API key"
          name="apiKey"
          id="apiKey"
          label="API Key"
          required={true}
        />
        <FormInput
          value={apiSecret}
          onChange={(event) => setApiSecret(event.target.value)}
          placeholder="Enter your API Secret"
          name="apiSecret"
          id="apiSecret"
          label="API Secret"
          required={true}
        />
      </div>
      <div id="import-button">
        <SubmitButton isLoading={isLoading} disabled={!apiKey || !apiSecret} />
      </div>
      {error && <ErrorDisplay message={error} mode="light" />}
    </form>
  );
}
