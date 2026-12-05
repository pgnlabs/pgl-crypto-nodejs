use napi::{
  bindgen_prelude::{AsyncTask, Buffer},
  Error, Env, Result, Task,
};

use crate::core::{CipherKind};
use napi_derive::napi;


fn napi_error(message: &'static str) -> Error {
  return Error::from_reason(message);
}


#[napi(object)]
pub struct LayerSpec {
  pub cipher_name: String,
}

#[napi(js_name = "protocolVersion")]
pub fn protocol_version() -> u32 {
  return 2;
}
