use std::io::Cursor;

use anyhow::{Result, bail};
use exif::{In, Reader, Tag};

const SOI: [u8; 2] = [0xFF, 0xD8];

/// Lee la orientación de la foto (1 = normal, 6 = girada 90°, etc.).
fn leer_orientacion(datos: &[u8]) -> Option<u16> {
    let exif = Reader::new()
        .read_from_container(&mut Cursor::new(datos))
        .ok()?;
    let campo = exif.get_field(Tag::Orientation, In::PRIMARY)?;
    campo.value.get_uint(0).map(|v| v as u16)
}

/// Un bloque EXIF mínimo que solo contiene la orientación.
fn exif_minimo(orientacion: u16) -> Vec<u8> {
    let mut v = vec![0xFF, 0xE1, 0x00, 0x22]; // marcador APP1 + longitud (34)
    v.extend_from_slice(b"Exif\0\0");
    v.extend_from_slice(&[0x4D, 0x4D, 0x00, 0x2A, 0x00, 0x00, 0x00, 0x08]); // cabecera TIFF
    v.extend_from_slice(&[0x00, 0x01]); // una sola entrada
    v.extend_from_slice(&[0x01, 0x12, 0x00, 0x03, 0x00, 0x00, 0x00, 0x01]); // etiqueta Orientation
    v.extend_from_slice(&orientacion.to_be_bytes());
    v.extend_from_slice(&[0x00, 0x00]); // relleno del campo de valor
    v.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]); // sin más bloques
    v
}

/// Indica si un bloque del JPG contiene metadatos que hay que quitar.
fn debe_eliminarse(marcador: u8, contenido: &[u8]) -> bool {
    match marcador {
        0xE1 => {
            contenido.starts_with(b"Exif\0\0")
                || contenido.starts_with(b"http://ns.adobe.com/xap/1.0/\0")
                || contenido.starts_with(b"http://ns.adobe.com/xmp/extension/\0")
        }
        // Índice de imágenes múltiples (MPF): apunta a las imágenes escondidas
        // tras la principal (miniaturas, mapas de profundidad, mapas HDR...).
        // El perfil de color (ICC) también va en APP2, pero ese se conserva.
        0xE2 => contenido.starts_with(b"MPF\0"),
        // Extensiones de EXIF y metadatos de algunas cámaras
        0xE3 => contenido.starts_with(b"Exif\0\0") || contenido.starts_with(b"Meta\0\0"),
        0xEC => true, // "Ducky" y "Picture Info": texto de la cámara
        0xED => true, // IPTC / Photoshop
        0xFE => true, // comentarios
        _ => false,
    }
}

/// Busca dónde termina la imagen principal del JPG.
/// `desde` es la posición del marcador SOS (el inicio de los datos de imagen).
/// Devuelve la posición justo después del marcador de fin (EOI), o `None` si
/// no lo encuentra. Todo lo que haya después ya no es la foto: algunos móviles
/// pegan ahí imágenes extra (profundidad, HDR) e incluso vídeos.
fn fin_de_imagen(datos: &[u8], desde: usize) -> Option<usize> {
    let mut i = desde;
    while i + 1 < datos.len() {
        if datos[i] != 0xFF {
            i += 1;
            continue;
        }
        match datos[i + 1] {
            0x00 | 0x01 | 0xD0..=0xD7 => i += 2, // byte de relleno, TEM, reinicios
            0xFF => i += 1,                      // relleno antes de un marcador
            0xD9 => return Some(i + 2),
            _ => {
                // Cualquier otro marcador (SOS, DHT...) trae su longitud
                if i + 4 > datos.len() {
                    return None;
                }
                let longitud = u16::from_be_bytes([datos[i + 2], datos[i + 3]]) as usize;
                if longitud < 2 {
                    return None;
                }
                i += 2 + longitud;
            }
        }
    }
    None
}

/// Escribe un tamaño en bytes de forma legible: "820 bytes", "340 KB", "1,2 MB".
fn tamano_legible(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{bytes} bytes")
    } else if bytes < 1024 * 1024 {
        format!("{} KB", bytes / 1024)
    } else {
        let mb = bytes as f64 / (1024.0 * 1024.0);
        format!("{mb:.1} MB").replace('.', ",")
    }
}

/// Indica si el EXIF de la foto guarda dentro una miniatura de la imagen.
fn tiene_miniatura(datos: &[u8]) -> bool {
    Reader::new()
        .read_from_container(&mut Cursor::new(datos))
        .map(|e| {
            e.get_field(Tag::JPEGInterchangeFormat, In::THUMBNAIL)
                .is_some()
        })
        .unwrap_or(false)
}

/// Cosas escondidas en un JPG que no son los metadatos de siempre:
/// una miniatura dentro del EXIF, imágenes extra (profundidad, HDR) o datos
/// pegados detrás de la foto. Devuelve una frase por cada hallazgo.
pub fn buscar_ocultos_jpeg(datos: &[u8]) -> Vec<String> {
    let mut hallazgos = Vec::new();
    if datos.len() < 4 || datos[..2] != SOI {
        return hallazgos;
    }

    if tiene_miniatura(datos) {
        hallazgos.push("Una miniatura de tu foto, guardada dentro de los metadatos.".to_string());
    }

    let mut hay_mpf = false;
    let mut sobrante = 0;
    let mut i = 2;
    while i + 4 <= datos.len() && datos[i] == 0xFF {
        let marcador = datos[i + 1];
        if marcador == 0xFF {
            i += 1;
            continue;
        }
        if marcador == 0xDA {
            if let Some(fin) = fin_de_imagen(datos, i) {
                sobrante = datos.len() - fin;
            }
            break;
        }
        let longitud = u16::from_be_bytes([datos[i + 2], datos[i + 3]]) as usize;
        let fin = i + 2 + longitud;
        if longitud < 2 || fin > datos.len() {
            break;
        }
        if marcador == 0xE2 && datos[i + 4..fin].starts_with(b"MPF\0") {
            hay_mpf = true;
        }
        i = fin;
    }

    if hay_mpf {
        let mut frase = String::from(
            "Imágenes extra escondidas en el fichero (mapa de profundidad, HDR u otra versión de la foto)",
        );
        if sobrante > 0 {
            frase.push_str(&format!(": {}", tamano_legible(sobrante)));
        }
        frase.push('.');
        hallazgos.push(frase);
    } else if sobrante > 0 {
        hallazgos.push(format!(
            "Datos escondidos detrás de la foto ({}), como otra imagen o un vídeo corto.",
            tamano_legible(sobrante)
        ));
    }

    hallazgos
}

/// Devuelve una copia del JPG sin metadatos, sin tocar los píxeles.
/// Conserva únicamente la orientación para que la foto no se vea girada.
pub fn limpiar_jpeg(datos: &[u8]) -> Result<Vec<u8>> {
    if datos.len() < 4 || datos[..2] != SOI {
        bail!("El fichero no es un JPG válido");
    }

    let orientacion = leer_orientacion(datos);

    let mut salida = Vec::with_capacity(datos.len());
    salida.extend_from_slice(&SOI);
    if let Some(o) = orientacion
        && o != 1
    {
        salida.extend_from_slice(&exif_minimo(o));
    }

    let mut i = 2;
    loop {
        if i + 4 > datos.len() || datos[i] != 0xFF {
            bail!("Estructura de JPG inesperada");
        }
        let marcador = datos[i + 1];

        // Bytes de relleno antes de un marcador
        if marcador == 0xFF {
            i += 1;
            continue;
        }

        // Empiezan los datos de la imagen: se copian hasta el final de la imagen
        // principal. Lo que venga detrás (imágenes extra, vídeos) se descarta.
        // Si no se encuentra el final, se copia todo para no estropear la foto.
        if marcador == 0xDA {
            let fin = fin_de_imagen(datos, i).unwrap_or(datos.len());
            salida.extend_from_slice(&datos[i..fin]);
            return Ok(salida);
        }

        let longitud = u16::from_be_bytes([datos[i + 2], datos[i + 3]]) as usize;
        let fin = i + 2 + longitud;
        if longitud < 2 || fin > datos.len() {
            bail!("Bloque de JPG con longitud incorrecta");
        }

        let segmento = &datos[i..fin];
        if !debe_eliminarse(marcador, &segmento[4..]) {
            salida.extend_from_slice(segmento);
        }
        i = fin;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpg_de_prueba() -> Vec<u8> {
        let mut v = vec![0xFF, 0xD8];
        v.extend_from_slice(&[0xFF, 0xE1, 0x00, 0x0C]);
        v.extend_from_slice(b"Exif\0\0");
        v.extend_from_slice(&[1, 2, 3, 4]);
        v.extend_from_slice(&[0xFF, 0xDB, 0x00, 0x04, 0xAA, 0xBB]);
        v.extend_from_slice(&[0xFF, 0xFE, 0x00, 0x05, b'h', b'o', b'l']);
        v.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0x11, 0x22, 0xFF, 0xD9]);
        v
    }

    #[test]
    fn quita_exif_y_comentarios_pero_conserva_la_imagen() {
        let limpio = limpiar_jpeg(&jpg_de_prueba()).unwrap();
        assert_eq!(
            limpio,
            vec![
                0xFF, 0xD8, 0xFF, 0xDB, 0x00, 0x04, 0xAA, 0xBB, 0xFF, 0xDA, 0x00, 0x02, 0x11, 0x22,
                0xFF, 0xD9
            ]
        );
    }

    #[test]
    fn quita_el_indice_mpf_pero_conserva_el_perfil_de_color() {
        let mut jpg = vec![0xFF, 0xD8];
        jpg.extend_from_slice(&[0xFF, 0xE2, 0x00, 0x07]);
        jpg.extend_from_slice(b"MPF\0");
        jpg.extend_from_slice(&[9]);
        let icc = [
            0xFF, 0xE2, 0x00, 0x0F, b'I', b'C', b'C', b'_', b'P', b'R', b'O', b'F', b'I', b'L',
            b'E', 0, 1,
        ];
        jpg.extend_from_slice(&icc);
        jpg.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0x11, 0x22, 0xFF, 0xD9]);

        let limpio = limpiar_jpeg(&jpg).unwrap();
        assert!(!limpio.windows(4).any(|w| w == b"MPF\0"));
        assert!(limpio.windows(11).any(|w| w == b"ICC_PROFILE"));
    }

    #[test]
    fn descarta_lo_que_hay_detras_de_la_imagen_principal() {
        let mut jpg = vec![0xFF, 0xD8, 0xFF, 0xDA, 0x00, 0x02, 0x11, 0x22, 0xFF, 0xD9];
        // Una segunda imagen pegada detrás, como hacen algunos móviles
        jpg.extend_from_slice(&[0xFF, 0xD8, 0xFF, 0xE1, 0x00, 0x08]);
        jpg.extend_from_slice(b"secreto");

        let limpio = limpiar_jpeg(&jpg).unwrap();
        assert_eq!(
            limpio,
            vec![0xFF, 0xD8, 0xFF, 0xDA, 0x00, 0x02, 0x11, 0x22, 0xFF, 0xD9]
        );
    }

    #[test]
    fn un_ff_00_dentro_de_los_datos_no_cuenta_como_final() {
        // 0xFF 0x00 es un byte de datos, y los reinicios (RST) tampoco acaban la imagen
        let mut jpg = vec![0xFF, 0xD8, 0xFF, 0xDA, 0x00, 0x02];
        jpg.extend_from_slice(&[0x11, 0xFF, 0x00, 0x22, 0xFF, 0xD0, 0x33, 0xFF, 0xD9]);
        jpg.extend_from_slice(b"basura");

        let limpio = limpiar_jpeg(&jpg).unwrap();
        assert_eq!(limpio.len(), jpg.len() - 6);
        assert!(limpio.ends_with(&[0x33, 0xFF, 0xD9]));
    }

    #[test]
    fn un_jpg_progresivo_con_varios_barridos_se_copia_entero() {
        let mut jpg = vec![0xFF, 0xD8];
        jpg.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0x11, 0x22]);
        jpg.extend_from_slice(&[0xFF, 0xC4, 0x00, 0x04, 0xFF, 0xD9]); // DHT con bytes raros
        jpg.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0x33, 0xFF, 0xD9]);

        assert_eq!(limpiar_jpeg(&jpg).unwrap(), jpg);
    }

    #[test]
    fn un_jpg_normal_no_tiene_nada_escondido() {
        assert!(buscar_ocultos_jpeg(&jpg_de_prueba()).is_empty());
    }

    #[test]
    fn detecta_imagenes_extra_con_su_tamano() {
        let mut jpg = vec![0xFF, 0xD8, 0xFF, 0xE2, 0x00, 0x07];
        jpg.extend_from_slice(b"MPF\0");
        jpg.extend_from_slice(&[9]);
        jpg.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0x11, 0x22, 0xFF, 0xD9]);
        jpg.extend(std::iter::repeat_n(0u8, 2048));

        let hallazgos = buscar_ocultos_jpeg(&jpg);
        assert_eq!(hallazgos.len(), 1);
        assert!(hallazgos[0].contains("Imágenes extra"));
        assert!(hallazgos[0].contains("2 KB"));
    }

    #[test]
    fn detecta_datos_pegados_detras_de_la_foto() {
        let mut jpg = vec![0xFF, 0xD8, 0xFF, 0xDA, 0x00, 0x02, 0x11, 0x22, 0xFF, 0xD9];
        jpg.extend_from_slice(b"video");

        let hallazgos = buscar_ocultos_jpeg(&jpg);
        assert_eq!(hallazgos.len(), 1);
        assert!(hallazgos[0].contains("5 bytes"));
    }

    #[test]
    fn los_tamanos_se_escriben_en_espanol() {
        assert_eq!(tamano_legible(820), "820 bytes");
        assert_eq!(tamano_legible(340 * 1024), "340 KB");
        assert_eq!(tamano_legible(1_258_291), "1,2 MB");
    }

    #[test]
    fn rechaza_ficheros_que_no_son_jpg() {
        assert!(limpiar_jpeg(b"esto no es una foto").is_err());
    }

    #[test]
    fn conserva_solo_la_orientacion() {
        let mut jpg = vec![0xFF, 0xD8];
        jpg.extend_from_slice(&exif_minimo(6));
        jpg.extend_from_slice(&[0xFF, 0xDB, 0x00, 0x04, 0xAA, 0xBB]);
        jpg.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0x11, 0x22, 0xFF, 0xD9]);

        assert_eq!(leer_orientacion(&jpg), Some(6));

        let limpio = limpiar_jpeg(&jpg).unwrap();
        assert_eq!(leer_orientacion(&limpio), Some(6));
    }
}
