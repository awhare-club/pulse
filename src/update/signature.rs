//! Only exes signed with awhare's release key are installed. CI signs every release with the
//! private key, which lives only in the repository's secrets; the public half is built in here.

use ed25519_dalek::{Signature, VerifyingKey};

const PUBLIC_KEY: [u8; 32] = [
    0x94, 0x15, 0x9e, 0x7f, 0x8e, 0x8e, 0x1b, 0xa1, 0x98, 0xad, 0x6c, 0x0f, 0x4f, 0x27, 0x15, 0x7e, 0x0f, 0x1a, 0x00,
    0x5e, 0xcf, 0x57, 0xc5, 0x2d, 0x21, 0x54, 0x6f, 0x6a, 0x22, 0x76, 0x64, 0xe4,
];

pub fn verify(file: &[u8], signature: &[u8]) -> Result<(), String> {
    let key = VerifyingKey::from_bytes(&PUBLIC_KEY).map_err(|_| "the built-in key is broken")?;
    let signature = Signature::from_slice(signature).map_err(|_| "the signature is malformed")?;
    key.verify_strict(file, &signature).map_err(|_| "the download's signature does not match; not installed".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MESSAGE: &[u8] = b"awhare pulse update key check";

    /// Made with `openssl pkeyutl -sign -rawin` and the release key, as CI signs.
    const SIGNATURE: &str = "030a37dfdb576f6b7d0657df233b241ad65a6d545d6467656a42bb25b56345fa\
                             76f19e74bcec59fdd7b318c5a49bba2e83a52b0cdc8c2ad14fce4887b0ed0c0f";

    fn bytes(hex: &str) -> Vec<u8> {
        (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect()
    }

    #[test]
    fn accepts_a_release_signature() {
        assert!(verify(MESSAGE, &bytes(SIGNATURE)).is_ok());
    }

    #[test]
    fn refuses_a_changed_file_or_signature() {
        assert!(verify(b"awhare pulse update key check!", &bytes(SIGNATURE)).is_err());
        let mut forged = bytes(SIGNATURE);
        forged[0] ^= 1;
        assert!(verify(MESSAGE, &forged).is_err());
        assert!(verify(MESSAGE, &[0; 10]).is_err());
    }
}
