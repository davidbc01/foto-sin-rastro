# Historial de cambios

Todos los cambios importantes del proyecto se apuntan aquí. Sigue el formato de [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y las versiones siguen [SemVer](https://semver.org/lang/es/).

## [0.2.0] - 2026-12-11

### Añadido

- **PNG y WebP**: se leen y se limpian, además de JPG y HEIC. En PNG se quitan EXIF, textos incrustados y fecha de modificación; en WebP, EXIF y XMP.
- **Lo que se esconde dentro del fichero**: el programa avisa de la miniatura EXIF, de las imágenes extra que guardan algunas cámaras y de los datos pegados tras el final de la imagen. Se ve en la línea de comandos y en la web.
- **Limpieza por lotes en la web**: se pueden soltar varias fotos a la vez y descargar un ZIP con todas las copias limpias. Las que no se puedan limpiar se saltan y se avisa.
- **Política de seguridad de contenido (CSP)** en la web: el navegador solo permite cargar recursos del propio sitio y bloquea las peticiones a otros servidores.
- **Comando `sin-rastro estructura <foto>`**: enseña por dentro cómo está hecho un HEIC (elementos, tamaños y referencias entre ellos). Sirve para averiguar qué esconden las fotos del iPhone.
- `SECURITY.md`, `CHANGELOG.md` y `CONTRIBUTING.md`.

### Cambiado

- En JPG, la limpieza ahora también quita la miniatura, las imágenes extra de la cámara (MPF), otros bloques de datos de cámara y lo pegado tras el final de la imagen. Se sigue conservando la orientación y el perfil de color, y la imagen no se recomprime.
- Una foto sin metadatos legibles pero con cosas escondidas ya no se da por limpia en la línea de comandos.
- El README y la web explican los formatos nuevos y sus límites.

### Limitaciones conocidas

- En PNG y WebP no se conserva la orientación.
- En HEIC solo se vacían EXIF y XMP; no se avisa ni se limpia lo que esconden las imágenes auxiliares.

## [0.1.0]

Primera versión.

- Lee los metadatos de fotos JPG y HEIC y muestra el modelo del móvil, la fecha y la ubicación.
- Guarda una copia limpia sin metadatos (`_limpia`).
- Programa de línea de comandos (`sin-rastro`) y web que ejecuta el mismo código Rust compilado a WebAssembly en el navegador, sin subir nada.
- Publicación de la web en GitHub Pages.
