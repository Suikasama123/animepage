//! TOTP (RFC 6238) implementado sobre HMAC-SHA1.
//!
//! Se implementa explícitamente para poder controlar la ventana de reloj y el
//! rechazo de códigos ya utilizados (prevención de replay).

use data_encoding::BASE32_NOPAD;
use hmac::{Hmac, Mac};
use sha1::Sha1;
use subtle::ConstantTimeEq;

type HmacSha1 = Hmac<Sha1>;

pub const PASO_SEGUNDOS: i64 = 30;

pub fn generar_secreto() -> String {
    let mut bytes = [0u8; 20];
    getrandom::getrandom(&mut bytes).expect("el sistema no tiene entropía disponible");
    BASE32_NOPAD.encode(&bytes)
}

pub fn decodificar_secreto(secreto: &str) -> Option<Vec<u8>> {
    let limpio: String = secreto
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '=')
        .collect::<String>()
        .to_ascii_uppercase();
    BASE32_NOPAD.decode(limpio.as_bytes()).ok()
}

pub fn codigo_en_paso(secreto: &str, paso: i64) -> Option<String> {
    let clave = decodificar_secreto(secreto)?;
    let mut mac = HmacSha1::new_from_slice(&clave).ok()?;
    mac.update(&(paso as u64).to_be_bytes());
    let hash = mac.finalize().into_bytes();
    let offset = (hash[19] & 0x0f) as usize;
    let binario = (((hash[offset] & 0x7f) as u32) << 24)
        | ((hash[offset + 1] as u32) << 16)
        | ((hash[offset + 2] as u32) << 8)
        | (hash[offset + 3] as u32);
    Some(format!("{:06}", binario % 1_000_000))
}

pub fn paso_actual() -> i64 {
    chrono::Utc::now().timestamp() / PASO_SEGUNDOS
}

/// Devuelve el paso aceptado o `None`. Se admite ±1 paso y se rechaza
/// cualquier paso menor o igual al último utilizado.
pub fn verificar(secreto: &str, codigo: &str, ultimo_paso: Option<i64>) -> Option<i64> {
    if codigo.len() != 6 || !codigo.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let actual = paso_actual();
    for paso in (actual - 1)..=(actual + 1) {
        if let Some(ultimo) = ultimo_paso {
            if paso <= ultimo {
                continue;
            }
        }
        if let Some(esperado) = codigo_en_paso(secreto, paso) {
            if esperado.as_bytes().ct_eq(codigo.as_bytes()).into() {
                return Some(paso);
            }
        }
    }
    None
}

pub fn uri(secreto: &str, email: &str) -> String {
    let nombre = format!("Nakama Store:{email}");
    let etiqueta = urlencoding::encode(&nombre);
    let emisor = urlencoding::encode("Nakama Store");
    format!(
        "otpauth://totp/{etiqueta}?secret={secreto}&issuer={emisor}&algorithm=SHA1&digits=6&period=30"
    )
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn genera_y_valida_codigo() {
        let secreto = generar_secreto();
        let paso = paso_actual();
        let codigo = codigo_en_paso(&secreto, paso).unwrap();
        assert_eq!(verificar(&secreto, &codigo, None), Some(paso));
        // Un código ya usado no se acepta de nuevo.
        assert_eq!(verificar(&secreto, &codigo, Some(paso)), None);
    }

    #[test]
    fn rechaza_formatos_invalidos() {
        let secreto = generar_secreto();
        assert!(verificar(&secreto, "12345", None).is_none());
        assert!(verificar(&secreto, "abcdef", None).is_none());
    }
}
