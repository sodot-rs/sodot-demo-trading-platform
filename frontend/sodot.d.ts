declare module '@sodot/sodot-hmac-key-sharing' {
  export function splitHmacSha256KeyIntoShares(key: Uint8Array): string[];
}