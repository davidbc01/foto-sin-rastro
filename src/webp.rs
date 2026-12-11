//! Limpieza de WebP: se quitan los bloques EXIF y XMP y lo que haya detrás
//! del fichero. Los píxeles no se tocan.

use anyhow::{Result, bail};

/// Bits del bloque VP8X que avisan de que hay EXIF (0x08) y XMP (0x04).
const BANDERAS_METADATOS: u8 = 0x08 | 0x04;

pub fn es_webp(datos: &[u8]) -> bool {
    datos.len() >= 12 && &datos[..4] == b"RIFF" && &datos[8..12] == b"WEBP"
}

struct Bloque<'a> {
    tipo: [u8; 4],
    datos: &'a [u8],
}

/// Lee los bloques del WebP. Devuelve los bloques y cuántos bytes sobran
/// detrás del final que declara el propio fichero.
fn leer_bloques(datos: &[u8]) -> Result<(Vec<Bloque<'_>>, usize)> {
    if !es_webp(datos) {
        bail!("El fichero no es un WebP válido");
    }
    let tamano = u32::from_le_bytes([datos[4], datos[5], datos[6], datos[7]]) as usize;
    let total = tamano + 8;
    if tamano < 4 || total > datos.len() {
        bail!("WebP incompleto o con el tamaño mal declarado");
    }

    let mut bloques = Vec::new();
    let mut i = 12;
    while i + 8 <= total {
        let tipo = [datos[i], datos[i + 1], datos[i + 2], datos[i + 3]];
        let longitud =
            u32::from_le_bytes([datos[i + 4], datos[i + 5], datos[i + 6], datos[i + 7]]) as usize;
        let fin = i + 8 + longitud;
        if fin > total {
            bail!("WebP con un bloque de longitud incorrecta");
        }
        bloques.push(Bloque {
            tipo,
            datos: &datos[i + 8..fin],
        });
        i = fin + (longitud % 2); // los bloques se rellenan a número par
    }
    Ok((bloques, datos.len() - total))
}

/// Devuelve una copia del WebP sin metadatos, sin tocar los píxeles.
pub fn limpiar_webp(datos: &[u8]) -> Result<Vec<u8>> {
    let (bloques, _) = leer_bloques(datos)?;

    let mut cuerpo = b"WEBP".to_vec();
    for b in &bloques {
        if &b.tipo == b"EXIF" || &b.tipo == b"XMP " {
            continue;
        }
        let mut contenido = b.datos.to_vec();
        if &b.tipo == b"VP8X" && !contenido.is_empty() {
            contenido[0] &= !BANDERAS_METADATOS;
        }
        cuerpo.extend_from_slice(&b.tipo);
        cuerpo.extend_from_slice(&(contenido.len() as u32).to_le_bytes());
        cuerpo.extend_from_slice(&contenido);
        if contenido.len() % 2 == 1 {
            cuerpo.push(0);
        }
    }

    let mut salida = b"RIFF".to_vec();
    salida.extend_from_slice(&(cuerpo.len() as u32).to_le_bytes());
    salida.extend_from_slice(&cuerpo);
    Ok(salida)
}

/// Cosas escondidas en un WebP: datos de edición (XMP) y datos tras el final.
pub fn buscar_ocultos_webp(datos: &[u8]) -> Vec<String> {
    let Ok((bloques, sobrante)) = leer_bloques(datos) else {
        return Vec::new();
    };
    let mut hallazgos = Vec::new();
    if bloques.iter().any(|b| &b.tipo == b"XMP ") {
        hallazgos.push("Datos de edición (XMP): programa usado, fechas...".to_string());
    }
    if sobrante > 0 {
        hallazgos.push(format!(
            "Datos escondidos detrás de la imagen ({}).",
            crate::tamano_legible(sobrante)
        ));
    }
    hallazgos
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bloque(tipo: &[u8; 4], datos: &[u8]) -> Vec<u8> {
        let mut v = tipo.to_vec();
        v.extend_from_slice(&(datos.len() as u32).to_le_bytes());
        v.extend_from_slice(datos);
        if datos.len() % 2 == 1 {
            v.push(0);
        }
        v
    }

    fn envolver(bloques: &[Vec<u8>]) -> Vec<u8> {
        let cuerpo: Vec<u8> = bloques.iter().flatten().copied().collect();
        let mut v = b"RIFF".to_vec();
        v.extend_from_slice(&((cuerpo.len() + 4) as u32).to_le_bytes());
        v.extend_from_slice(b"WEBP");
        v.extend(cuerpo);
        v
    }

    fn webp_de_prueba() -> Vec<u8> {
        let vp8x = [0x08 | 0x04 | 0x20, 0, 0, 0, 9, 0, 0, 9, 0, 0];
        envolver(&[
            bloque(b"VP8X", &vp8x),
            bloque(b"ICCP", b"perfil"),
            bloque(b"VP8 ", &[1, 2, 3]),
            bloque(b"EXIF", b"MM\0*"),
            bloque(b"XMP ", b"<x/>"),
        ])
    }

    #[test]
    fn quita_exif_y_xmp_y_apaga_sus_banderas() {
        let limpio = limpiar_webp(&webp_de_prueba()).unwrap();
        let vp8x = [0x20, 0, 0, 0, 9, 0, 0, 9, 0, 0];
        let esperado = envolver(&[
            bloque(b"VP8X", &vp8x),
            bloque(b"ICCP", b"perfil"),
            bloque(b"VP8 ", &[1, 2, 3]),
        ]);
        assert_eq!(limpio, esperado);
    }

    #[test]
    fn descarta_lo_que_hay_detras_del_fichero() {
        let mut webp = webp_de_prueba();
        webp.extend_from_slice(b"secreto");
        let limpio = limpiar_webp(&webp).unwrap();
        assert!(!limpio.windows(7).any(|w| w == b"secreto"));
        let hallazgos = buscar_ocultos_webp(&webp);
        assert_eq!(hallazgos.len(), 2);
        assert!(hallazgos[0].contains("XMP"));
        assert!(hallazgos[1].contains("7 bytes"));
    }

    #[test]
    fn rechaza_un_webp_truncado_o_falso() {
        assert!(limpiar_webp(b"esto no es un webp").is_err());
        let mut webp = webp_de_prueba();
        webp.truncate(webp.len() - 4);
        assert!(limpiar_webp(&webp).is_err());
    }
}
