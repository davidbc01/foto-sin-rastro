use anyhow::{Result, bail};

use crate::heic::limpiar_heic;
use crate::limpieza::{buscar_ocultos_jpeg, limpiar_jpeg};
use crate::png::{FIRMA as FIRMA_PNG, buscar_ocultos_png, limpiar_png};
use crate::webp::{buscar_ocultos_webp, es_webp, limpiar_webp};

/// Detecta el formato de la foto y devuelve una copia limpia con la extensión que le toca.
pub fn limpiar(datos: &[u8]) -> Result<(Vec<u8>, &'static str)> {
    if datos.starts_with(&[0xFF, 0xD8]) {
        Ok((limpiar_jpeg(datos)?, "jpg"))
    } else if datos.starts_with(&FIRMA_PNG) {
        Ok((limpiar_png(datos)?, "png"))
    } else if es_webp(datos) {
        Ok((limpiar_webp(datos)?, "webp"))
    } else if datos.len() >= 12 && &datos[4..8] == b"ftyp" {
        let extension = match &datos[8..12] {
            b"avif" | b"avis" => "avif",
            _ => "heic",
        };
        let (limpio, _bloques) = limpiar_heic(datos)?;
        Ok((limpio, extension))
    } else {
        bail!("Formato no soportado: de momento solo JPG, PNG, WebP y HEIC")
    }
}

/// Cosas escondidas en la foto más allá de los metadatos de siempre.
/// En HEIC todavía no se buscan: devuelve una lista vacía.
pub fn buscar_ocultos(datos: &[u8]) -> Vec<String> {
    if datos.starts_with(&[0xFF, 0xD8]) {
        buscar_ocultos_jpeg(datos)
    } else if datos.starts_with(&FIRMA_PNG) {
        buscar_ocultos_png(datos)
    } else if es_webp(datos) {
        buscar_ocultos_webp(datos)
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rechaza_formatos_desconocidos() {
        assert!(limpiar(b"esto no es una foto").is_err());
    }

    #[test]
    fn reconoce_png_y_webp_por_su_cabecera() {
        let mut png = FIRMA_PNG.to_vec();
        png.extend_from_slice(&[0, 0, 0, 0, b'I', b'E', b'N', b'D', 0, 0, 0, 0]);
        assert_eq!(limpiar(&png).unwrap().1, "png");

        let webp = b"RIFF\x04\x00\x00\x00WEBP";
        assert_eq!(limpiar(webp).unwrap().1, "webp");
    }
}
