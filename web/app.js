const $ = (id) => document.getElementById(id);
const raiz = document.documentElement;
const zona = $("zona");
const entrada = $("archivo");
const SVG_NS = "http://www.w3.org/2000/svg";

let motor = null; // el módulo de Rust (WebAssembly), cuando está cargado
let urlVista = null;
let urlDescarga = null;

// ---------- cosas de la página que no dependen del wasm ----------

// Tema claro / oscuro (el valor inicial lo pone el script de la cabecera)
$("tema").addEventListener("click", () => {
  const nuevo = raiz.dataset.tema === "oscuro" ? "claro" : "oscuro";
  raiz.dataset.tema = nuevo;
  try {
    localStorage.setItem("tema", nuevo);
  } catch {}
});

// Enlaces internos sin "#algo" en la dirección
const comportamiento = () =>
  matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth";

document.querySelectorAll("[data-ir]").forEach((enlace) => {
  enlace.addEventListener("click", (e) => {
    e.preventDefault();
    $(enlace.dataset.ir)?.scrollIntoView({ behavior: comportamiento() });
  });
});
document.querySelectorAll("[data-arriba]").forEach((enlace) => {
  enlace.addEventListener("click", (e) => {
    e.preventDefault();
    window.scrollTo({ top: 0, behavior: comportamiento() });
  });
});

// Las secciones aparecen al hacer scroll
const observador = new IntersectionObserver(
  (entradas) => {
    for (const e of entradas) {
      if (e.isIntersecting) {
        e.target.classList.add("visto");
        observador.unobserve(e.target);
      }
    }
  },
  { threshold: 0.18, rootMargin: "0px 0px -6% 0px" }
);
document.querySelectorAll(".revela").forEach((el) => observador.observe(el));

// Línea bajo la barra al bajar
const barra = $("top");
const marcarBarra = () => barra.toggleAttribute("data-sombra", window.scrollY > 8);
window.addEventListener("scroll", marcarBarra, { passive: true });
marcarBarra();

// ---------- motor Rust (WebAssembly) ----------
try {
  const modulo = await import("./pkg/foto_sin_rastro.js");
  await modulo.default();
  motor = modulo;
  const v = "v" + modulo.version();
  document.querySelectorAll(".ver").forEach((el) => (el.textContent = v));
} catch (error) {
  console.error("No se pudo cargar el motor:", error);
  $("zona-texto").textContent =
    "No se pudo cargar el programa. Recarga la página; si sigue igual, avísanos.";
}

// ---------- entrada de la foto ----------
zona.addEventListener("click", () => entrada.click());
zona.addEventListener("keydown", (e) => {
  if (e.key === "Enter" || e.key === " ") {
    e.preventDefault();
    entrada.click();
  }
});
zona.addEventListener("dragover", (e) => {
  e.preventDefault();
  zona.classList.add("encima");
});
zona.addEventListener("dragleave", () => zona.classList.remove("encima"));
zona.addEventListener("drop", (e) => {
  e.preventDefault();
  zona.classList.remove("encima");
  recibir(e.dataTransfer.files);
});
entrada.addEventListener("change", () => {
  recibir(entrada.files);
  entrada.value = "";
});
$("otra").addEventListener("click", () => {
  $("resultado").classList.add("oculto");
  zona.classList.remove("oculto");
});
$("lote-otra").addEventListener("click", () => {
  vaciarLote();
  $("lote").classList.add("oculto");
  zona.classList.remove("oculto");
});

// Una foto: la pantalla de siempre. Varias: la lista del lote.
function recibir(archivos) {
  const lista = Array.from(archivos);
  if (lista.length === 1) procesar(lista[0]);
  else if (lista.length > 1) procesarLote(lista);
}

// ---------- utilidades ----------
function nombreBase(nombre) {
  const i = nombre.lastIndexOf(".");
  return i > 0 ? nombre.slice(0, i) : nombre;
}

// Formatos que el navegador sabe enseñar como vista previa (JPG, PNG y WebP)
function sePuedeVer(bytes) {
  const jpg = bytes[0] === 0xff && bytes[1] === 0xd8;
  const png = bytes[0] === 0x89 && bytes[1] === 0x50 && bytes[2] === 0x4e && bytes[3] === 0x47;
  const webp =
    bytes[0] === 0x52 && bytes[1] === 0x49 && bytes[2] === 0x46 && bytes[3] === 0x46 &&
    bytes[8] === 0x57 && bytes[9] === 0x45 && bytes[10] === 0x42 && bytes[11] === 0x50;
  return jpg || png || webp;
}

// HEIC/HEIF: la caja "ftyp" empieza en el byte 4
function esHeic(bytes) {
  return bytes[4] === 0x66 && bytes[5] === 0x74 && bytes[6] === 0x79 && bytes[7] === 0x70;
}

// "16/11/2026 19:36:30" -> "16/11/2026 a las 19:36:30"
function partirFecha(texto) {
  const m = /^(\S+) (\S+)$/.exec(texto);
  return m ? `${m[1]} a las ${m[2]}` : texto;
}

// Icono de Lucide desde el sprite (iconos.svg)
function icono(nombre, clases) {
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.setAttribute("class", clases);
  svg.setAttribute("aria-hidden", "true");
  const uso = document.createElementNS(SVG_NS, "use");
  uso.setAttribute("href", `iconos.svg#${nombre}`);
  svg.append(uso);
  return svg;
}

// Siempre textContent: los metadatos de una foto no son de fiar.
function linea(nombreIcono, prefijo, dato, sufijo, vacio, nivel, orden) {
  const li = document.createElement("li");
  li.className =
    "flex items-start gap-3 border-b border-linea py-4 text-[1.08rem] leading-[1.6] motion-safe:animate-aparece";
  li.style.animationDelay = `${0.55 + orden * 0.25}s`;

  const texto = document.createElement("span");
  if (dato) {
    li.dataset.nivel = nivel;
    const s = document.createElement("span");
    s.className = "dato";
    s.textContent = dato;
    texto.append(prefijo, s, sufijo);
  } else {
    li.classList.add("text-suave");
    texto.textContent = vacio;
  }
  li.append(icono(nombreIcono, "icono mt-1.5 size-5 text-suave"), texto);
  return li;
}

// Una cosa escondida dentro del fichero (miniatura, imágenes extra, datos pegados).
function lineaOculta(texto, orden) {
  const li = document.createElement("li");
  li.className =
    "oculta flex items-start gap-3 border-b border-linea py-4 text-[1.08rem] leading-[1.6] motion-safe:animate-aparece";
  li.style.animationDelay = `${0.55 + orden * 0.25}s`;
  const t = document.createElement("span");
  t.textContent = texto;
  li.append(icono("layers", "icono mt-1.5 size-5 text-suave"), t);
  return li;
}

function resumen(texto, tipo) {
  const r = $("resumen");
  const color =
    tipo === "alto" ? " font-semibold text-aviso" : tipo === "limpio" ? " font-semibold text-limpio" : "";
  r.className = "mb-6 text-[1.02rem] motion-safe:animate-aparece" + color;
  r.textContent = texto;
}

function ponerVista(archivo, bytes) {
  const marco = $("marco");
  marco.replaceChildren();
  if (urlVista) URL.revokeObjectURL(urlVista);
  urlVista = null;

  if (sePuedeVer(bytes)) {
    urlVista = URL.createObjectURL(archivo);
    const img = document.createElement("img");
    img.alt = "Vista previa de tu foto (solo en tu navegador)";
    img.src = urlVista;
    marco.append(img);
  } else {
    const d = document.createElement("div");
    d.className = "sinvista";
    d.textContent = "Tu navegador no sabe enseñar fotos HEIC, pero la hemos analizado igual.";
    marco.append(d);
  }

  // Reinicia la caída de la polaroid y el flash
  const foto = $("foto");
  foto.classList.remove("cae");
  void foto.offsetWidth;
  foto.classList.add("cae");
}

// ---------- análisis ----------
async function procesar(archivo) {
  if (!motor) {
    $("zona-texto").textContent = "El programa no está cargado todavía. Recarga la página.";
    return;
  }
  const bytes = new Uint8Array(await archivo.arrayBuffer());

  let info = null;
  try {
    info = motor.revelar(bytes);
  } catch {
    info = null;
  }

  zona.classList.add("oculto");
  $("lote").classList.add("oculto");
  $("resultado").classList.remove("oculto");
  $("titulo").textContent = archivo.name;
  $("intro").textContent = "Esto es lo que esta foto le cuenta a quien la reciba:";
  $("mapa").classList.add("oculto");
  $("mapa").onclick = null;
  $("descargar").disabled = false;
  $("descargar-texto").textContent = "Quitar todo y descargar";
  $("descargar-icono").setAttribute("href", "iconos.svg#eraser");
  $("nota").textContent = "";
  ponerVista(archivo, bytes);

  const lat = info?.latitud;
  const lon = info?.longitud;
  const hayUbic = lat !== undefined && lon !== undefined;
  const movil = info ? [info.marca, info.modelo].filter(Boolean).join(" ") : "";
  const fecha = info?.fecha ? partirFecha(info.fecha) : "";

  // Cosas escondidas dentro del fichero (miniatura, imágenes extra, datos pegados)
  let extra = [];
  try {
    extra = Array.from(motor.ocultos(bytes));
  } catch {
    extra = [];
  }

  $("lista").replaceChildren(
    linea("smartphone", "La hiciste con ", movil, ".", "No dice con qué móvil se hizo.", "medio", 0),
    linea("clock", "La hiciste el ", fecha, ".", "No lleva fecha ni hora.", "medio", 1),
    linea(
      "map-pin",
      "Estabas en las coordenadas ",
      hayUbic ? `${lat.toFixed(5)}, ${lon.toFixed(5)}` : "",
      ".",
      "No lleva ubicación.",
      "alto",
      2
    ),
    ...extra.map((texto, i) => lineaOculta(texto, 3 + i))
  );

  if (hayUbic) {
    resumen(
      "Con esto, cualquiera que reciba la foto tal cual puede saber dónde estabas, con margen de metros.",
      "alto"
    );
    $("mapa").classList.remove("oculto");
    $("mapa").onclick = () => {
      const ok = confirm(
        "Para ver el mapa se abrirá OpenStreetMap con estas coordenadas, " +
          "así que ese sitio web las conocerá. ¿Continuar?"
      );
      if (ok) {
        window.open(
          `https://www.openstreetmap.org/?mlat=${lat}&mlon=${lon}#map=17/${lat}/${lon}`,
          "_blank",
          "noopener,noreferrer"
        );
      }
    };
  } else if (movil || fecha) {
    resumen("No lleva ubicación, pero sí cuenta con qué móvil y cuándo la hiciste.", "");
  } else if (extra.length) {
    resumen("No lleva datos a la vista, pero esconde cosas dentro del fichero.", "");
  } else {
    resumen("No hemos encontrado datos ocultos legibles en esta foto.", "");
    $("nota").textContent = "Si el archivo no es un JPG, PNG, WebP o HEIC válido, al limpiar te avisaremos.";
  }

  $("descargar").onclick = () => descargar(archivo, bytes);

  $("resultado").scrollIntoView({ behavior: comportamiento(), block: "center" });
}

// ---------- limpieza ----------
function descargar(archivo, bytes) {
  let limpio;
  try {
    limpio = motor.limpiar(bytes);
  } catch (e) {
    $("nota").textContent = `No se pudo limpiar: ${e.message ?? e}`;
    return;
  }

  if (urlDescarga) URL.revokeObjectURL(urlDescarga);
  urlDescarga = URL.createObjectURL(
    new Blob([limpio.datos], { type: "application/octet-stream" })
  );
  const a = document.createElement("a");
  a.href = urlDescarga;
  a.download = `${nombreBase(archivo.name)}_limpia.${limpio.extension}`;
  document.body.appendChild(a);
  a.click();
  a.remove();

  // Rotulador negro: primero se tapa, luego se sustituye el texto de verdad
  document.querySelectorAll("#lista .dato").forEach((s) => {
    const largo = Math.min(Math.max(s.textContent.length, 8), 24);
    s.classList.add("tachado");
    setTimeout(() => (s.textContent = "x".repeat(largo)), 700);
  });

  // Lo escondido dentro del fichero se tacha
  document.querySelectorAll("#lista .oculta").forEach((li) => li.classList.add("text-suave", "line-through"));

  $("intro").textContent = "Esto es lo que ya no podrá contar:";
  $("mapa").classList.add("oculto");
  $("descargar-texto").textContent = "Descargada";
  $("descargar-icono").setAttribute("href", "iconos.svg#check");
  $("descargar").disabled = true;
  resumen("Copia limpia descargada. Envía esa, no la original.", "limpio");
  $("nota").textContent = "La original sigue intacta en tu dispositivo: bórrala si ya no la necesitas.";
}

// ---------- lote: varias fotos y un ZIP ----------
const MAX_LOTE = 200;
let filasLote = []; // { archivo, valido, vista }

function vaciarLote() {
  for (const f of filasLote) if (f.vista) URL.revokeObjectURL(f.vista);
  filasLote = [];
  $("lote-lista").replaceChildren();
}

function resumenFila(info, extra) {
  const hayUbic = info?.latitud !== undefined && info?.longitud !== undefined;
  const partes = [];
  if (hayUbic) partes.push("lleva ubicación");
  if (info?.marca || info?.modelo) partes.push("móvil");
  if (info?.fecha) partes.push("fecha");
  if (extra.length) partes.push(extra.length === 1 ? "1 cosa escondida" : `${extra.length} cosas escondidas`);
  if (!partes.length) return { texto: "Sin datos legibles", ubic: false };
  const texto = partes.join(" · ");
  return { texto: texto.charAt(0).toUpperCase() + texto.slice(1), ubic: hayUbic };
}

function filaLote(archivo, vista, resumen, valido) {
  const li = document.createElement("li");
  li.className = "flex items-center gap-3.5 border-b border-linea py-3";

  const mini = document.createElement("div");
  mini.className = "grid size-12 shrink-0 place-items-center overflow-hidden rounded bg-papel-2 text-suave";
  if (vista) {
    const img = document.createElement("img");
    img.alt = "";
    img.loading = "lazy";
    img.decoding = "async";
    img.className = "size-full object-cover";
    img.src = vista;
    mini.append(img);
  } else {
    mini.append(icono("image-up", "icono size-5"));
  }

  const texto = document.createElement("div");
  texto.className = "min-w-0 flex-1";
  const nombre = document.createElement("p");
  nombre.className = "truncate font-semibold";
  nombre.textContent = archivo.name;
  const estado = document.createElement("p");
  estado.className = "estado text-[.95rem] " + (resumen.ubic ? "font-semibold text-aviso" : "text-suave");
  estado.textContent = valido ? resumen.texto : "Formato no soportado: solo JPG, PNG, WebP o HEIC";
  texto.append(nombre, estado);

  li.append(mini, texto);
  return li;
}

async function procesarLote(archivos) {
  if (!motor) {
    $("zona-texto").textContent = "El programa no está cargado todavía. Recarga la página.";
    return;
  }
  vaciarLote();
  const sobran = Math.max(0, archivos.length - MAX_LOTE);
  const lista = archivos.slice(0, MAX_LOTE);

  zona.classList.add("oculto");
  $("resultado").classList.add("oculto");
  $("lote").classList.remove("oculto");
  $("lote-titulo").textContent = `${lista.length} fotos`;
  $("lote-nota").textContent = sobran
    ? `Son demasiadas de golpe: de momento se cogen las primeras ${MAX_LOTE}. Las otras ${sobran} puedes hacerlas en otra tanda.`
    : "";
  $("lote-descargar").disabled = true;
  $("lote-descargar-texto").textContent = "Quitar todo y descargar ZIP";
  $("lote-icono").setAttribute("href", "iconos.svg#eraser");

  let conUbicacion = 0;
  let conDatos = 0;
  let validas = 0;
  const filas = [];

  for (let i = 0; i < lista.length; i++) {
    const archivo = lista[i];
    $("lote-resumen").textContent = `Leyendo la foto ${i + 1} de ${lista.length}…`;
    const bytes = new Uint8Array(await archivo.arrayBuffer());
    const valido = sePuedeVer(bytes) || esHeic(bytes);

    let info = null;
    let extra = [];
    if (valido) {
      try {
        info = motor.revelar(bytes);
      } catch {
        info = null;
      }
      try {
        extra = Array.from(motor.ocultos(bytes));
      } catch {
        extra = [];
      }
    }
    const resumen = resumenFila(info, extra);
    if (valido) validas++;
    if (resumen.ubic) conUbicacion++;
    if (valido && resumen.texto !== "Sin datos legibles") conDatos++;

    const vista = valido && sePuedeVer(bytes) ? URL.createObjectURL(archivo) : null;
    filasLote.push({ archivo, valido, vista });
    filas.push(filaLote(archivo, vista, resumen, valido));
    $("lote-lista").replaceChildren(...filas);
  }

  const r = $("lote-resumen");
  if (conUbicacion) {
    r.className = "mb-6 text-[1.02rem] font-semibold text-aviso";
    r.textContent =
      conUbicacion === 1
        ? "1 foto lleva ubicación: quien la reciba sabrá dónde estabas."
        : `${conUbicacion} fotos llevan ubicación: quien las reciba sabrá dónde estabas.`;
  } else {
    r.className = "mb-6 text-[1.02rem]";
    r.textContent = conDatos
      ? "Ninguna lleva ubicación, pero algunas cuentan cosas de ti."
      : "No hemos encontrado datos ocultos legibles.";
  }
  $("lote-descargar").disabled = validas === 0;
  $("lote-descargar").onclick = descargarLote;
  if (validas === 0) $("lote-nota").textContent = "Ninguna es un JPG, PNG, WebP o HEIC válido.";
}

// Nombres únicos dentro del ZIP: foto_limpia.jpg, foto_limpia (2).jpg...
function nombreUnico(nombre, usados) {
  if (!usados.has(nombre)) {
    usados.add(nombre);
    return nombre;
  }
  const i = nombre.lastIndexOf(".");
  const base = i > 0 ? nombre.slice(0, i) : nombre;
  const ext = i > 0 ? nombre.slice(i) : "";
  for (let n = 2; ; n++) {
    const prueba = `${base} (${n})${ext}`;
    if (!usados.has(prueba)) {
      usados.add(prueba);
      return prueba;
    }
  }
}

async function descargarLote() {
  const boton = $("lote-descargar");
  boton.disabled = true;
  const usados = new Set();
  const entradas = []; // { nombre, datos }
  const lista = $("lote-lista").children;
  let fallos = 0;

  for (let i = 0; i < filasLote.length; i++) {
    const { archivo, valido } = filasLote[i];
    if (!valido) {
      fallos++;
      continue;
    }
    $("lote-descargar-texto").textContent = `Limpiando ${i + 1} de ${filasLote.length}…`;
    const estado = lista[i].querySelector(".estado");
    try {
      const bytes = new Uint8Array(await archivo.arrayBuffer());
      const limpio = motor.limpiar(bytes);
      const nombre = nombreUnico(`${nombreBase(archivo.name)}_limpia.${limpio.extension}`, usados);
      entradas.push({ nombre, datos: limpio.datos });
      estado.className = "estado text-[.95rem] text-limpio";
      estado.textContent = "Copia limpia lista";
    } catch (e) {
      fallos++;
      estado.className = "estado text-[.95rem] text-aviso";
      estado.textContent = `No se pudo limpiar: ${e.message ?? e}`;
    }
  }

  if (!entradas.length) {
    $("lote-descargar-texto").textContent = "Quitar todo y descargar ZIP";
    $("lote-nota").textContent = "No se ha podido limpiar ninguna foto, así que no hay ZIP.";
    return;
  }

  const zip = crearZip(entradas);
  if (urlDescarga) URL.revokeObjectURL(urlDescarga);
  urlDescarga = URL.createObjectURL(zip);
  const a = document.createElement("a");
  a.href = urlDescarga;
  a.download = "fotos_limpias.zip";
  document.body.appendChild(a);
  a.click();
  a.remove();

  $("lote-descargar-texto").textContent = "Descargado";
  $("lote-icono").setAttribute("href", "iconos.svg#check");
  const r = $("lote-resumen");
  r.className = "mb-6 text-[1.02rem] font-semibold text-limpio";
  r.textContent = "ZIP con las copias limpias descargado. Envía esas, no las originales.";
  $("lote-nota").textContent =
    (fallos ? `${fallos} sin limpiar (mira la lista). ` : "") +
    "Las originales siguen intactas en tu dispositivo: bórralas si ya no las necesitas.";
}

// ---------- ZIP a mano (sin compresión: las fotos ya vienen comprimidas) ----------
const TABLA_CRC = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();

function crc32(datos) {
  let c = 0xffffffff;
  for (let i = 0; i < datos.length; i++) c = TABLA_CRC[(c ^ datos[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function crearZip(entradas) {
  const ahora = new Date();
  const hora = (ahora.getHours() << 11) | (ahora.getMinutes() << 5) | (ahora.getSeconds() >> 1);
  const fecha = ((Math.max(ahora.getFullYear(), 1980) - 1980) << 9) | ((ahora.getMonth() + 1) << 5) | ahora.getDate();
  const codificador = new TextEncoder();
  const trozos = [];
  const central = [];
  let posicion = 0;

  for (const { nombre, datos } of entradas) {
    const nombreBytes = codificador.encode(nombre);
    const crc = crc32(datos);

    const local = new DataView(new ArrayBuffer(30));
    local.setUint32(0, 0x04034b50, true);
    local.setUint16(4, 20, true); // versión necesaria
    local.setUint16(6, 0x0800, true); // nombres en UTF-8
    local.setUint16(8, 0, true); // sin compresión
    local.setUint16(10, hora, true);
    local.setUint16(12, fecha, true);
    local.setUint32(14, crc, true);
    local.setUint32(18, datos.length, true);
    local.setUint32(22, datos.length, true);
    local.setUint16(26, nombreBytes.length, true);
    local.setUint16(28, 0, true);

    const entrada = new DataView(new ArrayBuffer(46));
    entrada.setUint32(0, 0x02014b50, true);
    entrada.setUint16(4, 20, true);
    entrada.setUint16(6, 20, true);
    entrada.setUint16(8, 0x0800, true);
    entrada.setUint16(10, 0, true);
    entrada.setUint16(12, hora, true);
    entrada.setUint16(14, fecha, true);
    entrada.setUint32(16, crc, true);
    entrada.setUint32(20, datos.length, true);
    entrada.setUint32(24, datos.length, true);
    entrada.setUint16(28, nombreBytes.length, true);
    entrada.setUint32(42, posicion, true); // dónde empieza este fichero
    central.push(new Uint8Array(entrada.buffer), nombreBytes);

    trozos.push(new Uint8Array(local.buffer), nombreBytes, datos);
    posicion += 30 + nombreBytes.length + datos.length;
  }

  let tamanoCentral = 0;
  for (const c of central) tamanoCentral += c.length;

  const fin = new DataView(new ArrayBuffer(22));
  fin.setUint32(0, 0x06054b50, true);
  fin.setUint16(8, entradas.length, true);
  fin.setUint16(10, entradas.length, true);
  fin.setUint32(12, tamanoCentral, true);
  fin.setUint32(16, posicion, true);

  return new Blob([...trozos, ...central, new Uint8Array(fin.buffer)], { type: "application/zip" });
}
