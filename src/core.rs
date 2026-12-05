pub const MAX_LAYERS: usize = 0x0C;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CipherKind {
  Aes256Gcm,
  ChaCha20Poly1305,
}
