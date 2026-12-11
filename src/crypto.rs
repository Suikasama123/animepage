//! Cifrado de campos con AES-256-GCM y utilidades aleatorias.

use aes_gcm::{
    aead::{Aead, Payload},
    Aes256Gcm, KeyInit, Nonce,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};

use crate::error::{AppError, AppResult};

pub fn bytes_aleatorios(cantidad: usize) -> AppResult<Vec<u8>> {
    let mut bytes = vec![0u8; cantidad];
    getrandom::getrandom(&mut bytes)
        .map_err(|e| AppError::Internal(format!("sin entropía: {e}")))?;
    Ok(bytes)
}

pub fn token_urlsafe(cantidad: usize) -> AppResult<String> {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    Ok(URL_SAFE_NO_PAD.encode(bytes_aleatorios(cantidad)?))
}

pub fn cifrar(texto: &str, campo: &str, clave: &[u8; 32]) -> AppResult<String> {
    let cipher = Aes256Gcm::new_from_slice(clave)
        .map_err(|_| AppError::Internal("clave AES inválida".into()))?;
    let nonce_bytes = bytes_aleatorios(12)?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let aad = format!("nakama:{campo}:v1");
    let cifrado = cipher.encrypt(
        nonce,
        Payload {
            msg: texto.as_bytes(),
            aad: aad.as_bytes(),
        },
    )?;
    let mut combinado = nonce_bytes;
    combinado.extend_from_slice(&cifrado);
    Ok(format!("v1.{}", STANDARD.encode(combinado)))
}

pub fn descifrar(token: &str, campo: &str, clave: &[u8; 32]) -> AppResult<String> {
    let resto = token
        .strip_prefix("v1.")
        .ok_or_else(|| AppError::Internal("formato cifrado desconocido".into()))?;
    let crudo = STANDARD
        .decode(resto)
        .map_err(|_| AppError::Internal("base64 cifrado inválido".into()))?;
    if crudo.len() < 13 {
        return Err(AppError::Internal("dato cifrado truncado".into()));
    }
    let (nonce_bytes, cifrado) = crudo.split_at(12);
    let cipher = Aes256Gcm::new_from_slice(clave)
        .map_err(|_| AppError::Internal("clave AES inválida".into()))?;
    let aad = format!("nakama:{campo}:v1");
    let plano = cipher.decrypt(
        Nonce::from_slice(nonce_bytes),
        Payload {
            msg: cifrado,
            aad: aad.as_bytes(),
        },
    )?;
    String::from_utf8(plano).map_err(|_| AppError::Internal("texto cifrado no es UTF-8".into()))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let clave = [7u8; 32];
        let token = cifrar("Calle Falsa 123, Ciudad", "direccion_envio", &clave).unwrap();
        assert!(!token.contains("Calle"));
        assert_eq!(
            descifrar(&token, "direccion_envio", &clave).unwrap(),
            "Calle Falsa 123, Ciudad"
        );
    }

    #[test]
    fn aad_impide_mover_campos() {
        let clave = [9u8; 32];
        let token = cifrar("+15550100", "telefono", &clave).unwrap();
        assert!(descifrar(&token, "direccion_envio", &clave).is_err());
    }
}
