import { BalanceData } from "./types";

const API_BASE_URL = process.env.NEXT_PUBLIC_API_BASE_URL;
export { API_BASE_URL, type ApiError };

interface ApiError {
  err_type?: string;
  err_msg: string;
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

    if (errData.msg) {
      return { err_msg: errData.msg };
    }

    return {
      err_msg:
        errData.err_msg ||
        errData.message ||
        errData.error ||
        response.statusText ||
        `Error ${response.status}`,
    };
  } catch {
    return { err_msg: response.statusText || `Error ${response.status}` };
  }
}

export async function importApiKey(
  apiKey: string,
  secretShares: string[]
): Promise<{ apiKeyId: string } | { error: string }> {
  const url = `${API_BASE_URL}/import_key`;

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

export async function fetchUserBalance(apiKeyId: string): Promise<BalanceData> {
  if (!apiKeyId) {
    throw new Error("API Key ID is required to fetch balance.");
  }
  const url = `${API_BASE_URL}/balance?api_key_id=${apiKeyId}`;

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
  apiKeyId: string,
  spendAmount: number,
  spendCurrency: string,
  receiveCurrency: string
): Promise<{ success: boolean; message?: string; title?: string }> {
  if (!apiKeyId) throw new Error("API Key ID is required for buy order.");
  const url = `${API_BASE_URL}/buy?api_key_id=${encodeURIComponent(apiKeyId)}`;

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

    if (!response.ok) {
      const errorObj = await handleApiError(response);
      return {
        success: false,
        message: extractPolicyRejectionReason(errorObj.err_msg),
        title: errorObj.err_type,
      };
    }

    let successMessage = `${receiveCurrency} purchase initiated.`;
    try {
      const data = await response.json();
      successMessage = data?.message || successMessage;
    } catch (e) {
      console.error(e);
    }
    return { success: true, message: successMessage };
  } catch (error: any) {
    return {
      success: false,
      message: error.message || "Network error during buy order.",
    };
  }
}

export async function executeSellOrder(
  apiKeyId: string,
  spendAmount: number,
  spendCurrency: string,
  receiveCurrency: string
): Promise<{ success: boolean; message?: string; title?: string }> {
  if (!apiKeyId) throw new Error("API Key ID is required for sell order.");
  const url = `${API_BASE_URL}/sell?api_key_id=${encodeURIComponent(apiKeyId)}`;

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

    if (!response.ok) {
      const errorObject = await handleApiError(response);
      return {
        success: false,
        message: extractPolicyRejectionReason(errorObject.err_msg),
        title: errorObject.err_type,
      };
    }

    let successMessage = `${spendCurrency} sale initiated.`;
    try {
      const data = await response.json();
      successMessage = data?.message || successMessage;
    } catch (e) {
      console.error(e);
    }
    return { success: true, message: successMessage };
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
