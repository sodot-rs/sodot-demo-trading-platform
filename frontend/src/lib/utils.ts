export function isSessionClosedError(error: any): boolean {
  error = error.toString ? error.toString() : error;
  return (
    typeof error === "string" &&
    (error.includes("WebSocket error: Send failed: channel closed") ||
      error.includes("WebSocket connection not found"))
  );
}

export function formatDateTime(dateTime: string | number) {
  const date = new Date(dateTime);
  const day = String(date.getDate()).padStart(2, "0");
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const year = date.getFullYear();
  const hours = String(date.getHours()).padStart(2, "0");
  const minutes = String(date.getMinutes()).padStart(2, "0");
  const seconds = String(date.getSeconds()).padStart(2, "0");
  const milliseconds = String(date.getMilliseconds()).padStart(3, "0");

  return `${day}/${month}/${year} ${hours}:${minutes}:${seconds}.${milliseconds}`;
}
