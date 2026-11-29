//! Password-encrypted workbooks. Excel wraps the ordinary OOXML package in a compound file with
//! two streams, `EncryptionInfo` and `EncryptedPackage`. `craft-offcrypto` reads them (Agile and
//! Standard encryption; RC4, Extensible, certificate-only and rights-managed files are named as
//! unsupported); this module keeps GridCraft's error type.

/// Why an encrypted workbook couldn't be decrypted.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DecryptError {
    #[error("the password is incorrect")]
    WrongPassword,
    /// The scheme, e.g. "RC4" or "Extensible", to complete "uses {0} encryption".
    #[error("{0} encryption isn't supported")]
    Unsupported(String),
    #[error("the encrypted file is damaged ({0})")]
    Malformed(String),
}

impl From<craft_offcrypto::Error> for DecryptError {
    fn from(e: craft_offcrypto::Error) -> Self {
        use craft_offcrypto::Error as E;
        match e {
            E::WrongPassword | E::PasswordRequired => DecryptError::WrongPassword,
            E::Unsupported(scheme) => DecryptError::Unsupported(scheme),
            E::Malformed(detail) | E::TooLarge(detail) => DecryptError::Malformed(detail),
            e => DecryptError::Malformed(e.to_string()),
        }
    }
}

/// The plain OOXML package (a zip) inside an encrypted workbook.
pub fn decrypt(bytes: &[u8], password: &str) -> Result<Vec<u8>, DecryptError> {
    craft_offcrypto::decrypt(bytes, Some(password)).map_err(DecryptError::from)
}

/// Whether the right password could decrypt this encrypted workbook, checked without one. An
/// error names a scheme no password opens (RC4, rights management…) or damage, so callers can
/// say so instead of asking for a password first.
pub fn check_encryption(bytes: &[u8]) -> Result<(), DecryptError> {
    craft_offcrypto::check(bytes).map_err(DecryptError::from)
}

/// Whether a compound file holds an encryption stream, at any depth. A damaged directory falls
/// back to a search for the stream names, so the file is still reported as encrypted.
pub(crate) fn is_encrypted(bytes: &[u8]) -> bool {
    ["EncryptedPackage", "EncryptionInfo"].iter().any(|n| craft_cfb::has_entry_named(bytes, n, &craft_cfb::Limits::default()))
}

/// Excel's spin count for a new encryption password ([MS-OFFCRYPTO] 2.3.4.10).
pub const ENCRYPT_SPIN_COUNT: u32 = 100_000;

/// `package` (a plain OOXML package) encrypted with `password` as Excel's "Encrypt with Password"
/// stores it: Agile encryption, AES-256 with SHA-512 and [`ENCRYPT_SPIN_COUNT`], fresh random
/// salts and key each time. Fails, rather than writing weaker output, where no secure random
/// source is available. The error never quotes the password.
pub fn encrypt(package: &[u8], password: &str) -> Result<Vec<u8>, String> {
    craft_offcrypto::encrypt_with_spin_count(package, password, ENCRYPT_SPIN_COUNT).map_err(|e| format!("the workbook couldn't be encrypted ({e})"))
}
