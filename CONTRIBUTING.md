# Cómo contribuir

¡Gracias por querer ayudar! `foto-sin-rastro` es un proyecto pequeño, hecho para aprender Rust y para que cualquiera pueda limpiar sus fotos sin fiarse de nadie. Cualquier mejora es bienvenida, desde corregir una errata hasta añadir un formato.

## Antes de empezar

- Si vas a hacer un cambio grande, abre antes una [issue](https://github.com/davidbc01/foto-sin-rastro/issues) y lo hablamos, para no perder tu tiempo.
- Si es un **fallo de seguridad** (por ejemplo, una copia limpia que todavía lleva datos), no abras una issue pública: sigue [SECURITY.md](SECURITY.md).
- Los fallos con una foto concreta son muy útiles, pero **no subas fotos tuyas con ubicación real**. Genera una de prueba o describe cómo es.

## Lo que el proyecto no negocia

1. **Nada sale del dispositivo.** El programa de línea de comandos no usa la red y la web no debe hacer peticiones a otros servidores (la política CSP lo impide).
2. **Pocas dependencias.** Antes de añadir una, pregúntate si se puede hacer con lo que ya hay. Cada dependencia es código de otros que hay que fiarse.
3. **No se recomprime la imagen.** Limpiar es quitar bloques de datos, no volver a codificar los píxeles.
4. **Si limpia, que sea de verdad.** Un cambio que deje datos personales en la copia limpia cuenta como un fallo, aunque el resto funcione.

## Preparar el entorno

Necesitas [Rust](https://rustup.rs). Para la web también el target de WebAssembly, `wasm-bindgen-cli` y Node 22. Los pasos están en el apartado «Desarrollo de la web» del [README](README.md).

```
git clone https://github.com/davidbc01/foto-sin-rastro.git
cd foto-sin-rastro
cargo test
```

## Dónde está cada cosa

| Archivo | Qué hace |
|---|---|
| `src/lib.rs` | Lee los metadatos y convierte el GPS a coordenadas |
| `src/limpieza.rs` | Limpia JPG y busca lo que esconde dentro |
| `src/png.rs` | Limpia PNG |
| `src/webp.rs` | Limpia WebP |
| `src/heic.rs` | Limpia HEIC |
| `src/formatos.rs` | Detecta el formato y elige cómo limpiar |
| `src/web.rs` | Capa para el navegador (WebAssembly) |
| `src/main.rs` | La línea de comandos |
| `web/index.html`, `web/app.js` | La página y su lógica |
| `web/src/estilos.css` | Estilos propios y tema de Tailwind |

## Antes de abrir una PR

Comprueba que pasan estas tres cosas:

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Si tocas la web, además:

```
npm run construir
npm run servir
```

y prueba a mano con una foto JPG, una PNG, una WebP y una HEIC, mirando que la consola del navegador no muestra errores.

## Cómo escribir los cambios

- **Un cambio, una PR.** Es más fácil de revisar.
- **Tests:** si arreglas un fallo o añades un formato, añade un test. Los tests construyen los ficheros de prueba a mano en el propio código, así que no hacen falta fotos reales ni datos personales.
- **Mensajes de commit** cortos, en español y diciendo qué hace el cambio («Quita la miniatura de los JPG»).
- **Textos para el usuario** en castellano, claros y sin jerga. La gente que usa esto no tiene por qué saber qué es el EXIF.
- **Rama base:** `master`.

## Licencia

Al contribuir aceptas que tu aportación se publique bajo la [licencia MIT](LICENSE) del proyecto.
