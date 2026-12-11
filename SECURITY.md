# Política de seguridad

`foto-sin-rastro` es una herramienta de privacidad, así que un fallo de seguridad puede ser, sobre todo, **una foto «limpia» que todavía enseña datos que debería haber quitado**. Si encuentras uno, quiero saberlo.

## Versiones con soporte

Solo se corrigen fallos en la última versión publicada, que es la que usa la web.

## Cómo avisar

**No abras una issue pública.** Usa el aviso privado de GitHub:

1. Ve a la pestaña [Security](https://github.com/davidbc01/foto-sin-rastro/security) del repositorio.
2. Pulsa **Report a vulnerability**.
3. Cuéntame qué pasa y cómo reproducirlo. Si puedes, adjunta una foto de prueba **sin datos personales** (mejor una hecha a propósito).

Responderé en cuanto pueda. Este es un proyecto personal y gratuito, así que no prometo plazos, pero me lo tomo en serio.

## Qué cuenta como fallo

- Una copia limpia que conserva ubicación, modelo, fecha, comentarios u otros datos que la herramienta dice quitar.
- Una foto o un fichero manipulado que haga que el programa se cierre, se cuelgue o gaste memoria sin control.
- Cualquier cosa que haga que la web o el programa de línea de comandos envíen datos o fotos fuera de tu dispositivo. Lo único que debe contactar con otro servidor es el botón «Ver ese punto en un mapa», y solo si lo pulsas y aceptas el aviso.
- Una forma de saltarse la política de seguridad de contenido (CSP) de la web.

## Qué no cuenta

Estas cosas son limitaciones conocidas y están explicadas en el [README](README.md):

- Lo que se ve en los píxeles de la imagen (una fachada, un cartel, un rostro).
- El nombre y las fechas del archivo en tu sistema.
- Datos que algunos móviles guardan en HEIC fuera del EXIF y el XMP (miniaturas, mapas de profundidad).
- Formatos que la herramienta todavía no admite.
