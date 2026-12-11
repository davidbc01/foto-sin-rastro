//! Limpieza de PNG: se quitan los bloques con texto, EXIF y fecha, y lo que
//! haya detrás del final de la imagen. Los píxeles no se tocan.

use anyhow::{Result, bail};

pub const FIRMA: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// Bloques que cuentan cosas sobre la foto y que se quitan.
/// eXIf = EXIF · tEXt/zTXt/iTXt = texto (autor, programa, XMP...) · tIME = última modificación
const A_QUITAR: [&[u8; 4]; 5] = [b"eXIf", b"tEXt", b"zTXt", b"iTXt", b"tIME"];

struct Bloque<'a> {
    tipo: [u8; 4],
    datos: &'a [u8],
    /// Todo el bloque tal cual: longitud, tipo, datos y CRC.
    entero: &'a [u8],
}

/// Recorre los bloques del PNG hasta IEND. Devuelve los bloques y
/// cuántos bytes sobran detrás del final de la imagen.
fn leer_bloques(datos: &[u8]) -> Result<(Vec<Bloque<'_>>, usize)> {
    if !datos.starts_with(&FIRMA) {
        bail!("El fichero no es un PNG válido");
    }
    let mut bloques = Vec::new();
    let mut i = FIRMA.len();
    loop {
        if i + 12 > datos.len() {
            bail!("PNG incompleto: no llega al final de la imagen");
        }
        let longitud = u32::from_be_bytes([datos[i], datos[i + 1], datos[i + 2], datos[i + 3]]);
        let fin = i + 12 + longitud as usize;
        if fin > datos.len() {
            bail!("PNG con un bloque de longitud incorrecta");
        }
        let tipo = [datos[i + 4], datos[i + 5], datos[i + 6], datos[i + 7]];
        bloques.push(Bloque {
            tipo,
            datos: &datos[i + 8..fin - 4],
            entero: &datos[i..fin],
        });
        i = fin;
        if &tipo == b"IEND" {
            return Ok((bloques, datos.len() - i));
        }
    }
}

/// Devuelve una copia del PNG sin metadatos, sin tocar los píxeles.
pub fn limpiar_png(datos: &[u8]) -> Result<Vec<u8>> {
    let (bloques, _) = leer_bloques(datos)?;
    let mut salida = Vec::with_capacity(datos.len());
    salida.extend_from_slice(&FIRMA);
    for b in &bloques {
        if !A_QUITAR.contains(&&b.tipo) {
            salida.extend_from_slice(b.entero);
        }
    }
    Ok(salida)
}

/// Palabra clave de un bloque de texto (lo que va antes del primer 0).
fn palabra_clave(datos: &[u8]) -> String {
    let fin = datos.iter().position(|&b| b == 0).unwrap_or(datos.len());
    datos[..fin.min(40)]
        .iter()
        .map(|&b| b as char)
        .filter(|c| !c.is_control())
        .collect()
}

/// Cosas escondidas en un PNG: texto incrustado, fecha de modificación y datos tras el final.
pub fn buscar_ocultos_png(datos: &[u8]) -> Vec<String> {
    let Ok((bloques, sobrante)) = leer_bloques(datos) else {
        return Vec::new();
    };
    let mut hallazgos = Vec::new();

    let mut claves: Vec<String> = Vec::new();
    for b in &bloques {
        if [b"tEXt", b"zTXt", b"iTXt"].contains(&&b.tipo) {
            let clave = palabra_clave(b.datos);
            if !clave.is_empty() && !claves.contains(&clave) {
                claves.push(clave);
            }
        }
    }
    if !claves.is_empty() {
        let mut lista = claves
            .iter()
            .take(6)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        if claves.len() > 6 {
            lista.push_str("...");
        }
        hallazgos.push(format!("Texto guardado dentro de la imagen ({lista})."));
    }

    if bloques.iter().any(|b| &b.tipo == b"tIME") {
        hallazgos.push("La fecha de la última modificación del archivo.".to_string());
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
        let mut v = (datos.len() as u32).to_be_bytes().to_vec();
        v.extend_from_slice(tipo);
        v.extend_from_slice(datos);
        v.extend_from_slice(&[0, 0, 0, 0]); // CRC (no se comprueba)
        v
    }

    fn png_de_prueba() -> Vec<u8> {
        let mut v = FIRMA.to_vec();
        v.extend(bloque(b"IHDR", &[0; 13]));
        v.extend(bloque(b"tEXt", b"Software\0Editor 1.0"));
        v.extend(bloque(b"tIME", &[7, 234, 12, 11, 13, 45, 0]));
        v.extend(bloque(b"eXIf", b"MM\0*"));
        v.extend(bloque(b"IDAT", &[1, 2, 3]));
        v.extend(bloque(b"IEND", &[]));
        v
    }

    #[test]
    fn quita_texto_fecha_y_exif_pero_conserva_la_imagen() {
        let limpio = limpiar_png(&png_de_prueba()).unwrap();
        let mut esperado = FIRMA.to_vec();
        esperado.extend(bloque(b"IHDR", &[0; 13]));
        esperado.extend(bloque(b"IDAT", &[1, 2, 3]));
        esperado.extend(bloque(b"IEND", &[]));
        assert_eq!(limpio, esperado);
    }

    #[test]
    fn descarta_lo_que_hay_detras_de_iend() {
        let mut png = png_de_prueba();
        png.extend_from_slice(b"secreto");
        let limpio = limpiar_png(&png).unwrap();
        assert!(!limpio.windows(7).any(|w| w == b"secreto"));
        assert!(limpio.ends_with(&bloque(b"IEND", &[])));
    }

    #[test]
    fn cuenta_lo_que_lleva_escondido() {
        let mut png = png_de_prueba();
        png.extend_from_slice(b"secreto");
        let hallazgos = buscar_ocultos_png(&png);
        assert_eq!(hallazgos.len(), 3);
        assert!(hallazgos[0].contains("Software"));
        assert!(hallazgos[1].contains("modificación"));
        assert!(hallazgos[2].contains("7 bytes"));
    }

    #[test]
    fn rechaza_un_png_truncado_o_falso() {
        assert!(limpiar_png(b"esto no es un png").is_err());
        let mut png = png_de_prueba();
        png.truncate(png.len() - 6);
        assert!(limpiar_png(&png).is_err());
    }
}
