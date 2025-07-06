use std::future::Future;

pub trait BinanceRequestSigner {
    fn sign(&self, payload: &str) -> impl Future<Output = Result<Vec<u8>, anyhow::Error>> + Send;
}

/// Default HMAC-SHA256 implementation of the Signer trait
/// This one is not secure as it requires the secret key to be available fully on the trading machine.
#[derive(Clone)]
pub struct HmacSha256Signer<'a> {
    secret_key: &'a [u8],
}

impl<'a> HmacSha256Signer<'a> {
    pub fn new(secret_key: &'a [u8]) -> Self {
        HmacSha256Signer { secret_key }
    }
}

impl BinanceRequestSigner for HmacSha256Signer<'_> {
    async fn sign(&self, message: &str) -> Result<Vec<u8>, anyhow::Error> {
        use hmac::{Hmac, Mac};
        use sha2::Sha256;

        type HmacSha256 = Hmac<Sha256>;

        let mut mac =
            HmacSha256::new_from_slice(self.secret_key).expect("HMAC can take key of any size");
        mac.update(message.as_bytes());

        Ok(mac.finalize().into_bytes().to_vec())
    }
}

#[derive(Clone)]
pub struct Ed25519Signer {
    private_key: ed25519_dalek::SigningKey,
}

impl Ed25519Signer {
    pub fn new(private_key_bytes: [u8; 32]) -> Result<Self, anyhow::Error> {
        let private_key = ed25519_dalek::SigningKey::from_bytes(&private_key_bytes);

        Ok(Ed25519Signer { private_key })
    }
}

impl BinanceRequestSigner for Ed25519Signer {
    async fn sign(&self, message: &str) -> Result<Vec<u8>, anyhow::Error> {
        use ed25519_dalek::Signer;

        let signature = self.private_key.sign(message.as_bytes());
        Ok(signature.to_bytes().to_vec())
    }
}
