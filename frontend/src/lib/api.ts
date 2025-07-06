import { BalanceData } from "./types";
const API_BASE_URL = process.env.NEXT_PUBLIC_API_BASE_URL;
export { API_BASE_URL, type ApiError };

interface ApiError {
  err_type?: string;
  err_msg: string;
}

// WebSocket API Functions

export async function wsLogin(
  binanceApiKey: string,
  keyName: string
): Promise<{
  success: boolean;
  connectionId?: string;
  message?: string;
  error?: string;
}> {
  try {
    const response = await fetch(`${API_BASE_URL}/ws_login`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json",
      },
      body: JSON.stringify({
        binance_api_key: binanceApiKey,
        key_name: keyName,
      }),
    });

    if (!response.ok) {
      const errorObj = await handleApiError(response);
      return {
        success: false,
        error:
          errorObj.err_msg || `Failed to login (status ${response.status})`,
      };
    }

    const data = await response.json();
    return {
      success: data.status === "connected",
      connectionId: data.connection_id,
      message: data.message,
    };
  } catch (e: any) {
    return {
      success: false,
      error: e.message || "Network error during WebSocket login",
    };
  }
}

export async function executeTradingStrategy(
  connectionId: string,
  symbol?: string,
  quantity?: number,
  waitSeconds?: number
): Promise<{ success: boolean; results?: any[]; error?: string }> {
  try {
    const response = await fetch(
      `${API_BASE_URL}/ws_strategy?connection_id=${connectionId}`,
      {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          Accept: "application/json",
        },
        body: JSON.stringify({
          symbol,
          quantity,
          wait_seconds: waitSeconds,
        }),
      }
    );

    if (!response.ok) {
      const errorObj = await handleApiError(response);
      return {
        success: false,
        error:
          errorObj.err_msg ||
          `Failed to execute strategy (status ${response.status})`,
      };
    }

    const data = await response.json();
    console.log("Strategy execution response:", data);
    return {
      success: data.status === "completed",
      results: data.results,
    };
  } catch (e: any) {
    return {
      success: false,
      error: e.message || "Network error during strategy execution",
    };
  }
}

export async function wsDisconnect(
  connectionId: string
): Promise<{ success: boolean; message?: string }> {
  try {
    const response = await fetch(
      `${API_BASE_URL}/ws_disconnect?connection_id=${connectionId}`,
      {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          Accept: "application/json",
        },
      }
    );

    if (!response.ok) {
      const errorObj = await handleApiError(response);
      return {
        success: false,
        message:
          errorObj.err_msg ||
          `Failed to disconnect (status ${response.status})`,
      };
    }

    const data = await response.json();
    return {
      success: data.success,
      message: data.message,
    };
  } catch (e: any) {
    return {
      success: false,
      message: e.message || "Network error during WebSocket disconnect",
    };
  }
}

// REST API functions and utilities

export async function generateEd25519Key(
  customKeyName?: string
): Promise<
  { message: string; keyName: string; publicKeyPem: string } | { error: string }
> {
  try {
    const keygenResponse = await fetch(`${API_BASE_URL}/ed25519/generate_key`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json",
      },
      body: JSON.stringify({
        key_name: customKeyName,
      }),
    });

    if (!keygenResponse.ok) {
      const errorObj = await handleApiError(keygenResponse);
      return {
        error:
          errorObj.err_msg ||
          `Failed to generate key (status ${keygenResponse.status})`,
      };
    }

    const keygenData = await keygenResponse.json();

    return {
      publicKeyPem: keygenData.pubkey_pem,
      keyName: keygenData.key_name,
      message: keygenData.message,
    };
  } catch (e: any) {
    console.error("Error in generateEd25519Key:", e);
    return { error: e.message || "Network error during key generation" };
  }
}
export function extractPolicyRejectionReason(msg: string): string {
  const marker = "Rule rejected this operation due to:";
  const idx = msg.indexOf(marker);
  if (idx === -1) return msg;
  return msg
    .slice(idx + marker.length)
    .replace(/`/g, "")
    .trim();
}

async function handleApiError(response: Response): Promise<ApiError> {
  try {
    const errData: any = await response.json();

    if (errData.err_type && errData.err_msg) {
      return {
        err_type: errData.err_type,
        err_msg: extractPolicyRejectionReason(errData.err_msg),
      };
    }

    if (typeof errData.error === "string") {
      const payload = extractAnyErrorJson(errData.error);
      if (payload) {
        if (payload.err_type && payload.err_msg) {
          return {
            err_type: payload.err_type,
            err_msg: extractPolicyRejectionReason(payload.err_msg),
          };
        }
        if (payload.msg) {
          return { err_msg: payload.msg };
        }
      }
      return { err_msg: errData.error };
    }

    if (errData.msg || errData.message) {
      return { err_msg: errData.msg || errData.message };
    }

    return {
      err_msg:
        errData.err_msg ||
        errData.message ||
        errData.error ||
        response.statusText ||
        `Error ${response.status}`,
    };
  } catch (processingError) {
    return { err_msg: response.statusText || `Error ${response.status}` };
  }
}

export async function importApiKey(
  apiKey: string,
  secretShares: string[]
): Promise<{ apiKeyId: string } | { error: string }> {
  const url = `${API_BASE_URL}/hmac/import_secret`;

  try {
    const response = await fetch(url, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json",
      },
      body: JSON.stringify({
        api_key: apiKey,
        secret_shares: secretShares,
      }),
    });
    if (!response.ok) {
      const { err_msg } = await handleApiError(response);
      return { error: err_msg };
    }

    const data = await response.json();
    if (!data.api_key_id) {
      throw new Error("API response missing 'api_key_id'.");
    }
    return { apiKeyId: data.api_key_id };
  } catch (error: any) {
    throw error;
  }
}

export async function fetchUserBalance(
  apiKeyId: string | null,
  connectionId: string | null
): Promise<BalanceData> {
  if (!apiKeyId && !connectionId) {
    throw new Error(
      "API Key ID or ConnectionID is required for bakance fetch."
    );
  }
  const url = apiKeyId
    ? `${API_BASE_URL}/balance?api_key_id=${apiKeyId}`
    : `${API_BASE_URL}/balance?connection_id=${connectionId!}`;
  try {
    const response = await fetch(url, {
      method: "GET",
      headers: {
        Accept: "application/json",
      },
    });

    if (!response.ok) {
      const errorObject = await handleApiError(response);
      throw new Error(errorObject.err_msg);
    }

    const data = await response.json();
    if (data.total_amount == null || !data.amount_currency || !data.detailed) {
      throw new Error("Invalid balance data received from API.");
    }

    return data;
  } catch (error: any) {
    throw error;
  }
}

export async function executeBuyOrder(
  apiKeyId: string | null,
  connectionId: string | null,
  spendAmount: number,
  spendCurrency: string,
  receiveCurrency: string
): Promise<{ success: boolean; message?: string; title?: string }> {
  if (!apiKeyId && !connectionId)
    throw new Error("API Key ID or ConnectionID is required for buy order.");

  const url = apiKeyId
    ? `${API_BASE_URL}/buy?api_key_id=${apiKeyId}`
    : `${API_BASE_URL}/buy?connection_id=${connectionId!}`;

  try {
    const response = await fetch(url, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json",
      },
      body: JSON.stringify({
        spend_amount: spendAmount,
        spend_currency: spendCurrency,
        receive_currency: receiveCurrency,
      }),
    });

    const responseJson = await response.json();
    if (response.ok && responseJson.success) {
      const successMessage =
        responseJson?.message || `${receiveCurrency} purchase initiated.`;
      return { success: true, message: successMessage };
    }

    let errorMessage = "";
    let errorTitle = "";

    if (responseJson.message) {
      errorMessage = connectionId
        ? responseJson.message
        : extractPolicyRejectionReason(responseJson.message);
    } else {
      errorMessage =
        responseJson.error ||
        responseJson.err_msg ||
        responseJson.message ||
        `Error ${response.status}: ${response.statusText}`;

      errorTitle = responseJson.err_type || responseJson.title || "Error";

      errorMessage = extractPolicyRejectionReason(errorMessage);
    }

    return {
      success: false,
      message: errorMessage,
      title: errorTitle,
    };
  } catch (error: any) {
    console.error("Error executing buy order:", error);
    return {
      success: false,
      message: error.message || "Network error during buy order.",
    };
  }
}

export async function executeSellOrder(
  apiKeyId: string | null,
  connectionId: string | null,
  spendAmount: number,
  spendCurrency: string,
  receiveCurrency: string
): Promise<{ success: boolean; message?: string; title?: string }> {
  if (!apiKeyId && !connectionId)
    throw new Error("API Key ID or ConnectionID is required for sell order.");

  const url = apiKeyId
    ? `${API_BASE_URL}/sell?api_key_id=${apiKeyId}`
    : `${API_BASE_URL}/sell?connection_id=${connectionId!}`;

  try {
    const response = await fetch(url, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json",
      },
      body: JSON.stringify({
        spend_amount: spendAmount,
        spend_currency: spendCurrency,
        receive_currency: receiveCurrency,
      }),
    });

    const responseJson = await response.json();

    if (response.ok && responseJson.success) {
      const successMessage =
        responseJson?.message || `${spendCurrency} sale initiated.`;
      return { success: true, message: successMessage };
    }

    let errorMessage = "";
    let errorTitle = "";

    if (responseJson.message) {
      errorMessage = connectionId
        ? responseJson.message
        : extractPolicyRejectionReason(responseJson.message);
    } else {
      errorMessage =
        responseJson.error ||
        responseJson.err_msg ||
        responseJson.message ||
        `Error ${response.status}: ${response.statusText}`;

      errorTitle = responseJson.err_type || responseJson.title || "Error";

      errorMessage = extractPolicyRejectionReason(errorMessage);
    }

    return {
      success: false,
      message: errorMessage,
      title: errorTitle,
    };
  } catch (error: any) {
    return {
      success: false,
      message: error.message || "Network error during sell order.",
    };
  }
}

export async function fetchConversionRatio(
  spendCurrency: string,
  receiveCurrency: string
): Promise<{ receive_ratio: number }> {
  if (!spendCurrency || !receiveCurrency) {
    throw new Error("Both spend and receive currencies must be provided.");
  }
  const url = `${API_BASE_URL}/convert/${encodeURIComponent(
    receiveCurrency
  )}?spend_currency=${encodeURIComponent(spendCurrency)}`;

  try {
    const response = await fetch(url, {
      method: "GET",
      headers: {
        Accept: "application/json",
      },
    });

    if (!response.ok) {
      const errorObject = await handleApiError(response);
      throw new Error(errorObject.err_msg);
    }

    const data = await response.json();
    if (data.receive_ratio == null) {
      throw new Error("API response missing 'receive_ratio'.");
    }
    return data;
  } catch (error: any) {
    throw error;
  }
}

export async function fetchDepositAddress(
  apiKeyId: string,
  currency: string,
  network: string
): Promise<{ address: string }> {
  if (!apiKeyId || !currency || !network) {
    throw new Error("API Key ID, currency, and network are required.");
  }
  const url = `${API_BASE_URL}/deposit-address?api_key_id=${encodeURIComponent(
    apiKeyId
  )}&currency=${encodeURIComponent(currency)}&network=${encodeURIComponent(
    network
  )}`;

  try {
    const response = await fetch(url, {
      method: "GET",
      headers: {
        Accept: "application/json",
      },
    });

    if (!response.ok) {
      const errorObject = await handleApiError(response);
      throw new Error(errorObject.err_msg);
    }

    const data = await response.json();
    if (!data.address) {
      throw new Error("API response missing 'address'.");
    }
    return { address: data.address };
  } catch (error: any) {
    throw error;
  }
}

export async function validateAndGenerateApiKeyId(
  apiKey: string,
  apiSecret: string
): Promise<{ apiKeyId: string } | { error: string }> {
  await new Promise((resolve) => setTimeout(resolve, 1000));

  if (!apiKey || !apiSecret) {
    return { error: "Invalid API Key format." };
  }

  return { apiKeyId: "24567282" };
}

export function extractAnyErrorJson(
  errorMsg: string
): Record<string, any> | null {
  if (!errorMsg || typeof errorMsg !== "string") return null;

  const markers = [
    "response text: ",
    "Binance API error: ",
    "Binance client error:",
    "MPC Infra error:",
    /\{.*\}/,
  ];

  for (const marker of markers) {
    if (typeof marker === "string") {
      const idx = errorMsg.indexOf(marker);
      if (idx !== -1) {
        const jsonCandidate = extractJsonFromText(
          errorMsg.slice(idx + marker.length)
        );
        if (jsonCandidate) return jsonCandidate;
      }
    } else if (marker instanceof RegExp) {
      const match = errorMsg.match(marker);
      if (match && match[0]) {
        try {
          return JSON.parse(match[0]);
        } catch {}
      }
    }
  }

  return null;
}

function extractJsonFromText(text: string): Record<string, any> | null {
  try {
    return JSON.parse(text.trim());
  } catch {
    const start = text.indexOf("{");
    if (start === -1) return null;

    let end = -1;
    let depth = 0;
    let inString = false;
    let escapeNext = false;

    for (let i = start; i < text.length; i++) {
      const char = text[i];

      if (escapeNext) {
        escapeNext = false;
        continue;
      }

      if (char === "\\" && inString) {
        escapeNext = true;
        continue;
      }

      if (char === '"' && !escapeNext) {
        inString = !inString;
        continue;
      }

      if (inString) continue;

      if (char === "{") depth++;
      if (char === "}") {
        depth--;
        if (depth === 0) {
          end = i;
          break;
        }
      }
    }

    if (end > start) {
      try {
        return JSON.parse(text.slice(start, end + 1));
      } catch (e) {
        console.warn("Failed to parse extracted JSON:", e);
        return null;
      }
    }
  }

  return null;
}
