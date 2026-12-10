<div align="center">

# 🧹 EspacioCleaner

### *Descubre qué se está comiendo tu disco, sin borrar nada a escondidas*

Analizador de espacio en disco **multiplataforma** (**Windows**, **macOS** y **Linux**), escrito en **Rust**. Escanea una unidad o carpeta en paralelo y te muestra qué **programas**, **carpetas**, **tipos de archivo**, **duplicados** y **archivos pesados** ocupan tu espacio. Es **100 % de solo lectura**: la limpieza la decides y la haces tú.

![Plataforma](https://img.shields.io/badge/plataforma-Windows%20%7C%20macOS%20%7C%20Linux-0078d6)
![Lenguaje](https://img.shields.io/badge/lenguaje-Rust%20(edición%202024)-orange)
![GUI](https://img.shields.io/badge/GUI-iced%200.14-7b5cff)
![Paralelismo](https://img.shields.io/badge/escaneo-paralelo%20(rayon)-yellow)
![Hash](https://img.shields.io/badge/duplicados-BLAKE3-blueviolet)
![Modo](https://img.shields.io/badge/modo-solo%20lectura-brightgreen)
![Licencia](https://img.shields.io/badge/licencia-MIT-green)

</div>

---

## 📖 Tabla de contenidos

1. [¿Qué es EspacioCleaner?](#-qué-es-espaciocleaner)
2. [Características](#-características)
3. [Capturas](#-capturas)
4. [Compatibilidad por sistema operativo](#-compatibilidad-por-sistema-operativo)
5. [Requisitos](#-requisitos)
6. [Instalación y compilación](#-instalación-y-compilación)
7. [Cómo usarlo](#-cómo-usarlo)
8. [Las tres vistas de resultados](#-las-tres-vistas-de-resultados)
9. [Cómo funciona por dentro](#-cómo-funciona-por-dentro)
10. [Estructura del proyecto](#-estructura-del-proyecto)
11. [Personalización](#-personalización)
12. [Pruebas](#-pruebas)
13. [Solución de problemas](#-solución-de-problemas)
14. [Limitaciones conocidas](#-limitaciones-conocidas)
15. [Ideas para el futuro](#-ideas-para-el-futuro)
16. [Contribuir](#-contribuir)
17. [Licencia](#-licencia)

---

## 🔍 ¿Qué es EspacioCleaner?

**EspacioCleaner** es una aplicación de escritorio que responde a la pregunta de siempre: *¿dónde se fue mi espacio?*

En lugar de una lista plana de carpetas, organiza el resultado en tres vistas pensadas para tomar decisiones:

- **Programas y software:** cuánto ocupa *de verdad* cada aplicación, sumando su carpeta de instalación **y** sus datos y cachés (`AppData` y `ProgramData` en Windows, `~/Library` en macOS, `~/.local/share`, `~/.config` y `~/.cache` en Linux).
- **Carpetas y tipos:** navegador de carpetas por tamaño, distribución por tipo de archivo y una lista dedicada de todos tus PDFs.
- **Duplicados y pesados:** archivos idénticos (verificados byte a byte con **BLAKE3**), archivos con nombres parecidos (`informe (1).pdf`, `informe_final.pdf`…) y los archivos más grandes del disco.

> 🛡️ **Filosofía: limpieza 100 % manual y segura.** EspacioCleaner **nunca borra, mueve ni modifica** archivos. Cada resultado tiene un botón para abrirlo en el gestor de archivos de tu sistema (Explorador, Finder o tu gestor en Linux), y ahí decides tú.

> Repositorio: <https://github.com/miusarname2/EspacioCleaner>

---

## ✨ Características

- 💽 **Detección automática de unidades** y volúmenes locales y extraíbles, con espacio usado, libre y total.
- 📂 **Escaneo de cualquier carpeta** mediante el selector nativo del sistema o escribiendo la ruta.
- ⚡ **Escaneo paralelo** con `rayon`, sin privilegios de administrador.
- ⏱️ **Progreso en vivo** (archivos, carpetas, bytes y ruta actual) y **botón para cancelar** en cualquier momento.
- 🧩 **Inventario de programas** según el sistema operativo, con su **ícono real**:
  - **Windows:** claves `Uninstall` del registro; íconos extraídos del ejecutable.
  - **macOS:** paquetes `.app` (lee `Info.plist`); íconos `.icns`.
  - **Linux:** entradas `.desktop`; íconos del tema (`hicolor` / `pixmaps`).
- 🛠️ **Detección de software "invisible":** apps portables, herramientas de desarrollo (`.cargo`, `.rustup`, `.gradle`, `.docker`…), bibliotecas de juegos y carpetas grandes de datos y cachés.
- 🗂️ **8 categorías de archivo:** PDF, documentos, videos, imágenes, audio, instaladores/comprimidos, código/datos y otros.
- 👯 **Duplicados exactos** en tres fases (tamaño → hash parcial → hash completo BLAKE3).
- 🔤 **Nombres similares:** agrupa copias y versiones como `foto - copia.jpg`, `foto (2).jpg` o `foto_v3.jpg`.
- 🐘 **Top de archivos pesados** (≥ 10 MB) con filtros: todos, PDF, videos, instaladores/ZIP.
- 🔎 **Buscadores** en programas, PDFs y archivos pesados.
- 🪟 **Integración con el gestor de archivos:** abre carpetas o resalta el archivo exacto (Explorador, Finder o gestor compatible con `xdg-open`).
- 🌗 **Tema claro y oscuro.**
- 🔒 **Solo lectura:** ningún archivo se toca.

---

## 🖼️ Capturas

> Capturas tomadas en Windows; en macOS y Linux la interfaz es la misma.

| Inicio | Programas | Duplicados |
|--------|-----------|------------|
| ![Pantalla de inicio](docs/inicio.PNG) | ![Programas](docs/programas.PNG) | ![Duplicados](docs/duplicados.PNG) |

---

## 🖥️ Compatibilidad por sistema operativo

| Aspecto | Windows 10 / 11 | macOS | Linux |
|---------|-----------------|-------|-------|
| **Unidades** | Letras de unidad (Win32): fijas y extraíbles | Volúmenes montados vía `sysinfo`; el volumen de datos (`/System/Volumes/Data`) se usa para mostrar el espacio real de `/` | Puntos de montaje vía `sysinfo` (se filtran `tmpfs`, `squashfs`, `overlay`, `/proc`, `/sys`, `/snap`…) |
| **Programas instalados** | Registro (`HKLM` 64/32 bits y `HKCU`) | Paquetes `.app` + `~/Library/{Application Support, Caches, Containers, Group Containers, Developer}` | Entradas `.desktop` + `/opt`, `~/.local/share`, `~/.config`, `~/.cache`, Flatpak (`~/.var/app`) y Snap |
| **Íconos de apps** | Extraídos del `.exe` / `.dll` / `.ico` | `.icns` desde `Contents/Resources` | PNG / ICO / BMP / JPG del tema `hicolor` y `pixmaps` (los SVG no se renderizan) |
| **Abrir carpeta / resaltar archivo** | `explorer.exe` / `explorer.exe /select,` | `open` / `open -R` | `xdg-open` / D-Bus `FileManager1.ShowItems` (si falla, abre la carpeta contenedora) |
| **Rutas excluidas del análisis de duplicados** | `\Windows\`, `WinSxS`, `$Recycle.Bin`, `System Volume Information` | `/System/`, `/usr/`, `.Trash`, `/private/var/vm/` | `/proc`, `/sys`, `/dev`, `/usr/`, `/snap/`, papelera (`~/.local/share/Trash`) |
| **Carpetas virtuales omitidas al escanear** | — | `/dev`, `/net`, `/System/Volumes` | `/proc`, `/sys`, `/dev`, `/run`, `/lost+found` |
| **Archivos solo en la nube** (OneDrive, etc.) | Detectados y excluidos de duplicados | No se detectan | No se detectan |
| **Accesos directos del usuario** | Descargas, Documentos, Escritorio, Videos, Imágenes, Música, OneDrive, AppData | Descargas, Documentos, Escritorio, Imágenes, Música, Películas, Library | Descargas, Documentos, Escritorio, Imágenes, Música, Vídeos, `.local`, `.cache` |

> ℹ️ **Estado de las plataformas:** Windows es la plataforma de referencia (las capturas y las pruebas manuales del autor son de ahí). Las rutas de macOS y Linux están implementadas en el código, pero han tenido menos uso real; si encuentras algún problema, [abre un *issue*](https://github.com/miusarname2/EspacioCleaner/issues).

---

## 🧰 Requisitos

| Requisito | Detalle |
|-----------|---------|
| Sistema operativo | **Windows 10 / 11**, **macOS** o **Linux** con entorno gráfico |
| Rust | Toolchain estable con soporte para la **edición 2024** (Rust **1.85** o superior) |
| Compilador / enlazador | **Windows:** MSVC Build Tools (`x86_64-pc-windows-msvc`, el predeterminado de `rustup`). **macOS:** Xcode Command Line Tools (`xcode-select --install`). **Linux:** `gcc`/`clang` y `pkg-config` |
| GPU | La interfaz de `iced` renderiza con `wgpu` (Vulkan, Metal o DirectX 12) y cuenta con *fallback* por software |
| Permisos | Usuario normal; **no** requiere administrador ni `sudo` |

### Dependencias principales

| Crate | Plataforma | Para qué se usa |
|-------|------------|-----------------|
| [`iced`](https://github.com/iced-rs/iced) `0.14` | Todas | Interfaz gráfica (con `image`, `svg` y `tokio`) |
| [`tokio`](https://tokio.rs/) | Todas | Tareas en segundo plano para no congelar la interfaz |
| [`rayon`](https://github.com/rayon-rs/rayon) | Todas | Escaneo y hashing en paralelo |
| [`blake3`](https://github.com/BLAKE3-team/BLAKE3) | Todas | Hash rápido para verificar duplicados |
| [`rfd`](https://github.com/PolyMeilex/rfd) | Todas | Selector nativo de carpetas |
| [`winreg`](https://github.com/gentoo90/winreg-rs) | Windows | Lectura de programas instalados desde el registro |
| [`windows`](https://github.com/microsoft/windows-rs) | Windows | Unidades, espacio en disco y extracción de íconos (Win32) |
| [`sysinfo`](https://github.com/GuillaumeGomez/sysinfo) `0.40` | macOS y Linux | Listado de discos y espacio disponible |
| [`plist`](https://github.com/ebarnard/rust-plist) | macOS | Lectura de `Info.plist` de cada `.app` |
| [`icns`](https://github.com/mdsteele/rust-icns) | macOS | Decodificación de íconos `.icns` |
| [`image`](https://github.com/image-rs/image) | Linux | Decodificación de íconos PNG / ICO / BMP / JPEG |

---

## 📥 Instalación y compilación

### 1. Instalar Rust (si no lo tienes)

Descarga **rustup** desde <https://rustup.rs>.

- **Windows:** acepta la instalación de las **Visual Studio Build Tools** cuando te lo pida.
- **macOS:** ejecuta `xcode-select --install` si aún no tienes las herramientas de línea de comandos.
- **Linux:** instala un compilador y `pkg-config` con el gestor de tu distribución (por ejemplo, `sudo apt install build-essential pkg-config`).

```bash
rustc --version   # debe ser 1.85 o superior
```

### 2. Clonar el repositorio

```bash
git clone https://github.com/miusarname2/EspacioCleaner.git
cd EspacioCleaner
```

### 3. Ejecutar

```bash
# Modo desarrollo
cargo run

# Modo optimizado (recomendado: el escaneo es mucho más rápido)
cargo run --release
```

### 4. Generar el ejecutable

```bash
cargo build --release
```

El binario queda en:

| Sistema | Ruta |
|---------|------|
| Windows | `target\release\EspacioCleaner.exe` |
| macOS / Linux | `target/release/EspacioCleaner` |

Se puede copiar a cualquier carpeta: no necesita instalación.

> ⚠️ Compila **siempre en `--release`** para escanear discos completos. En modo debug el escaneo y el hashing son varias veces más lentos.

---

## 🚀 Cómo usarlo

1. **Abre la aplicación.** Verás las unidades o volúmenes detectados con su espacio usado y libre.
2. **Elige qué analizar:** haz clic en una unidad, pulsa **Elegir otra carpeta** o escribe la ruta a mano.
3. Pulsa **Iniciar escaneo rápido** y sigue el progreso en vivo. Puedes **Cancelar escaneo** cuando quieras.
4. Revisa los resultados en las **tres pestañas**.
5. Cuando encuentres algo que sobra, usa **Ver en Explorador / Finder / carpeta** o **Abrir carpeta** y elimínalo tú mismo (o desinstala el programa desde el panel de tu sistema: *Configuración → Aplicaciones* en Windows, el Finder en macOS o tu gestor de paquetes en Linux).
6. Usa **Reescanear ahora** para comprobar cuánto espacio recuperaste, o **Nuevo escaneo** para analizar otra ruta.

> 💡 Los textos de los botones se adaptan al sistema: **Ver en Explorador** (Windows), **Ver en Finder** (macOS) o **Ver en carpeta** (Linux).

### Resumen de controles

| Acción | Resultado |
|--------|-----------|
| Clic en una unidad | La selecciona como destino del análisis |
| **Elegir otra carpeta** | Abre el selector nativo del sistema |
| **Iniciar escaneo rápido** | Comienza el análisis en paralelo |
| **Cancelar escaneo** | Detiene el análisis sin esperar a que termine |
| Clic en un programa | Despliega sus carpetas (instalación, datos, caché…) |
| **Ver en Explorador / Finder / carpeta** | Abre el gestor de archivos con el archivo resaltado (cuando el sistema lo permite) |
| Botón de tema | Alterna entre modo claro y oscuro |

---

## 🗂️ Las tres vistas de resultados

Encima de las pestañas hay un resumen con el **tamaño total analizado**, el número de **apps**, el peso de **PDFs y documentos**, el **espacio recuperable por duplicados** y las **carpetas sin permiso** que se omitieron.

### 🧩 Programas y software

Cada programa aparece con su ícono, editor, versión, tamaño total y proporción del disco. Al desplegarlo se ve **dónde** vive cada parte:

| Rol de la carpeta | Windows | macOS | Linux |
|-------------------|---------|-------|-------|
| Instalación | `Program Files` / `Program Files (x86)` | Paquete `.app` | `/opt` |
| Datos locales y caché | `AppData\Local` | `Library/Caches` | `~/.cache` |
| Configuración y perfil | `AppData\Roaming` | `Library/Application Support` | `~/.config`, `~/.local/share` |
| Datos auxiliares / aislados | `AppData\LocalLow` | `Library/Containers`, `Group Containers` | Flatpak (`~/.var/app`), Snap (`~/snap`) |
| Datos compartidos | `ProgramData` | — | — |
| Biblioteca de juegos / partidas guardadas | Carpetas de juegos detectadas | — | — |

Los programas que no están registrados (portables, herramientas de desarrollo, carpetas `.algo` de tu perfil) aparecen como **"Detectado en disco"**.

### 📁 Carpetas y tipos

| Subpestaña | Qué muestra |
|------------|-------------|
| **Explorar carpetas** | Navegación por niveles, ordenada por tamaño, con accesos directos a las carpetas del usuario (ver [Compatibilidad](#-compatibilidad-por-sistema-operativo)) |
| **Distribución por tipo de archivo** | Bytes y cantidad de archivos por cada una de las 8 categorías |
| **Todos mis PDFs** | Los PDFs de 50 KB o más, de mayor a menor, con buscador |

### 👯 Duplicados y pesados

| Subpestaña | Qué muestra |
|------------|-------------|
| **Duplicados exactos** | Grupos de archivos idénticos (≥ 512 KB) y el espacio desperdiciado en cada grupo |
| **Nombres similares** | Archivos que parecen copias o versiones del mismo documento, aunque su contenido sea distinto |
| **Archivos más pesados** | Archivos de 10 MB o más, con filtros **Todos / Solo PDF / Videos / Instaladores / ZIP** |

---

## ⚙️ Cómo funciona por dentro

```mermaid
flowchart LR
    A[Unidad o carpeta] --> B[Escaneo recursivo<br/>en paralelo · rayon]
    B --> C[Estadísticas por carpeta<br/>y por categoría]
    B --> D[Candidatos:<br/>pesados · PDFs · duplicados]
    C --> E[Clasificación de programas<br/>según el sistema operativo]
    D --> F[Duplicados<br/>tamaño → hash parcial → BLAKE3]
    D --> G[Nombres similares<br/>normalización]
    E --> H[Interfaz iced]
    F --> H
    G --> H
```

El código específico de cada plataforma está aislado con `#[cfg(...)]`, de modo que cada sistema compila solo lo que necesita.

### Escaneo

- Recorre el árbol con `std::fs::read_dir` y **paraleliza con `rayon`** las subcarpetas hasta 5 niveles de profundidad; más abajo continúa de forma secuencial para no saturar el sistema.
- **Nunca sigue enlaces simbólicos ni *junctions*** de Windows, lo que evita bucles y tamaños contados dos veces.
- Omite **carpetas virtuales** que no ocupan disco real (`/proc`, `/sys`, `/dev`, `/run` en Linux; `/dev`, `/net`, `/System/Volumes` en macOS).
- Las carpetas sin permiso de lectura se **omiten y se cuentan** (`carpetas sin permiso`) en vez de detener el análisis.
- El progreso se comparte con contadores atómicos y la interfaz lo consulta cada **120 ms**, así que la ventana nunca se congela.
- La cancelación es cooperativa: cada hilo revisa la bandera y se detiene en cuanto puede.

### Programas

**Windows**

1. Lee las claves `Uninstall` del registro (`HKLM` de 64 y 32 bits, y `HKCU`).
2. Descarta componentes del sistema, actualizaciones, hotfixes y entradas hijas.
3. Asocia a cada programa su carpeta de instalación y, por coincidencia de nombre y editor, sus carpetas en `AppData` y `ProgramData`, evitando que una carpeta se asigne a dos programas.
4. Recoge las carpetas de software no reclamadas (apps portables, juegos, herramientas de desarrollo).
5. Extrae el ícono del ejecutable (`DisplayIcon` o el `.exe` más representativo) y lo convierte a RGBA.

**macOS**

1. Toma los paquetes `.app` de primer nivel encontrados durante el escaneo y lee su `Info.plist` (nombre, `CFBundleIdentifier`, versión e ícono).
2. Asocia carpetas de `~/Library` (`Application Support`, `Caches`, `Containers`, `Group Containers`, `Developer`) por nombre y por *bundle id*.
3. Decodifica el ícono `.icns` del paquete.

**Linux**

1. Lee las entradas `.desktop` de `/usr/share/applications`, `/usr/local/share/applications`, Flatpak, Snap y `~/.local/share/applications` (ignora las marcadas `NoDisplay`).
2. Asocia carpetas de `/opt`, `~/.local/share`, `~/.config`, `~/.cache`, `~/.var/app` y `snap` por nombre, identificador del `.desktop` y nombre del binario de `Exec`.
3. Busca el ícono en el tema `hicolor` y en `pixmaps`.

En las tres plataformas, las carpetas de software que no se asocian a ningún programa se muestran como **"Detectado en disco"**.

### Duplicados exactos

1. Solo considera archivos de **512 KB o más**, fuera de las rutas del sistema de cada plataforma (ver [Compatibilidad](#-compatibilidad-por-sistema-operativo)) y, en Windows, **sin incluir marcadores de posición en la nube** (por ejemplo, archivos de OneDrive no descargados), para no forzar su descarga.
2. Agrupa por **tamaño exacto**.
3. Calcula un **hash parcial** (primeros y últimos 16 KB + tamaño) para descartar rápido los falsos candidatos.
4. Confirma con el **hash BLAKE3 completo** del archivo.

### Nombres similares

Normaliza el nombre quitando sufijos como ` - copia`, ` - copy`, `_final`, `(1)`, `_v2`, `-3`… y agrupa los archivos con la misma base y extensión que no sean ya duplicados exactos.

### Límites internos

| Elemento | Umbral / límite |
|----------|-----------------|
| Archivo "pesado" | ≥ 10 MB (se muestran los 400 mayores) |
| PDF listado | ≥ 50 KB (se muestran los 500 mayores) |
| Candidato a duplicado | ≥ 512 KB |
| Carpeta registrada (fuera de los 4 primeros niveles) | ≥ 512 KB, salvo carpetas "importantes" de aplicaciones |
| Grupos de duplicados exactos | Máximo 250 |
| Grupos de nombres similares | Máximo 200 |
| Filas mostradas en "Explorar carpetas" | 300 por carpeta |

---

## 🧱 Estructura del proyecto

```
EspacioCleaner
├── Cargo.toml
├── Cargo.lock
├── LICENSE
├── README.md
├── docs/                # Capturas de pantalla usadas en este README
│   ├── inicio.PNG
│   ├── programas.PNG
│   └── duplicados.PNG
└── src
    ├── main.rs          # Aplicación iced: estado, mensajes, vistas y pestañas
    ├── scanner.rs       # Unidades y escaneo recursivo en paralelo (Win32 / sysinfo)
    ├── apps.rs          # Descubrimiento de programas (Windows, macOS y Linux) y armado del resultado
    ├── duplicates.rs    # Duplicados exactos (BLAKE3) y nombres similares
    ├── icons.rs         # Íconos: .exe/.dll/.ico (Windows), .icns (macOS), tema hicolor (Linux)
    ├── icons_svg.rs     # Íconos SVG de la interfaz y logo de la ventana
    ├── explorer.rs      # Abrir carpetas y resaltar archivos en el gestor de archivos
    ├── model.rs         # Tipos de datos, categorías y formato de tamaños
    └── styles.rs        # Paleta de colores y estilos (modo claro / oscuro)
```

---

## 🎨 Personalización

| Quieres cambiar… | Dónde |
|------------------|-------|
| Tamaño mínimo de archivo "pesado" | `MIN_HEAVY_FILE_BYTES` en `scanner.rs` |
| Tamaño mínimo de PDF listado | `MIN_PDF_BYTES` en `scanner.rs` |
| Tamaño mínimo para buscar duplicados | `MIN_DUP_CANDIDATE_BYTES` en `scanner.rs` |
| Tamaño mínimo de carpeta registrada | `MIN_RECORDED_FOLDER_BYTES` en `scanner.rs` |
| Cantidad de pesados / PDFs mostrados | `truncate(400)` / `truncate(500)` en `scan_directory` |
| Máximo de grupos de duplicados / similares | `MAX_DUPLICATE_GROUPS`, `MAX_SIMILAR_GROUPS` en `duplicates.rs` |
| Tamaño del bloque del hash parcial | `PARTIAL_CHUNK` en `duplicates.rs` |
| Sufijos que se consideran "copia" | `normalize_filename` en `duplicates.rs` |
| Rutas excluidas de duplicados (por sistema) | `is_system_excluded_for_dups` en `scanner.rs` |
| Carpetas virtuales omitidas al escanear | `should_skip_virtual_dir` en `scanner.rs` |
| Carpetas consideradas "padres de apps" | `is_important_app_parent` en `scanner.rs` |
| Volúmenes filtrados en macOS / Linux | `list_drives_unix` en `scanner.rs` |
| Extensiones de cada categoría | `FileCategory::from_extension` en `model.rs` |
| Accesos directos a carpetas del usuario | `build_user_shortcuts` en `apps.rs` |
| Directorios donde se buscan apps en Linux | `read_linux_desktop_apps` en `apps.rs` |
| Colores de los temas | `styles.rs` |
| Tamaño inicial y mínimo de la ventana | `window::Settings` en `main()` |
| Frecuencia de refresco del progreso | `Duration::from_millis(120)` en `main.rs` |

---

## 🧪 Pruebas

```bash
cargo test
```

Incluye pruebas de:

- Formato de tamaños y números (`format_bytes`, `format_count`).
- Clasificación de extensiones por categoría.
- Detección de unidades (en cada plataforma debe devolver al menos una).
- Escaneo de una carpeta temporal (conteo de archivos, bytes y PDFs).
- Detección de duplicados exactos y nombres similares.

---

## 🩺 Solución de problemas

| Problema | Posible solución |
|----------|------------------|
| Error `link.exe not found` (Windows) | Instala las **Visual Studio Build Tools** con la carga de trabajo *Desarrollo para el escritorio con C++*. |
| Error de compilador o `pkg-config` (Linux) | Instala `build-essential` y `pkg-config` (o el equivalente de tu distribución). |
| Error de herramientas de línea de comandos (macOS) | Ejecuta `xcode-select --install`. |
| Error sobre la edición 2024 | Actualiza Rust: `rustup update stable`. |
| La ventana no abre o sale en blanco (Linux) | Verifica que tengas drivers de GPU con Vulkan o instala `mesa-vulkan-drivers`; si no, `wgpu` usará el *fallback* por software, que es más lento. |
| El selector de carpetas no aparece (Linux) | `rfd` usa el portal `xdg-desktop-portal`: instala el backend de tu escritorio (GNOME, KDE…) o escribe la ruta a mano. |
| "Ver en carpeta" solo abre la carpeta, sin resaltar el archivo (Linux) | Tu gestor de archivos no implementa `org.freedesktop.FileManager1`; es el comportamiento esperado como alternativa. |
| El escaneo es muy lento | Compila con `--release`. Los discos mecánicos (HDD) también son bastante más lentos que los SSD. |
| Muchas "carpetas sin permiso" | Es esperado sin administrador: son carpetas protegidas del sistema o de otros usuarios. En macOS, algunas carpetas (Escritorio, Documentos, otras apps…) requieren conceder **Acceso total al disco** a la app o a la terminal desde donde la lanzas. |
| Un programa sale con tamaño pequeño o incompleto | Su carpeta puede no coincidir por nombre; revisa la sección "Detectado en disco" o explora sus carpetas a mano. |
| Un programa aparece sin ícono | No se encontró su ícono o es de un formato no soportado (por ejemplo, SVG en Linux); se muestra una insignia genérica. |
| No aparecen duplicados que sé que existen | Revisa que pesen ≥ 512 KB, que no estén en carpetas excluidas del sistema y, en Windows, que no sean archivos de OneDrive solo en la nube. |
| Se abre una consola junto a la ventana (Windows) | Ver [Limitaciones conocidas](#-limitaciones-conocidas). |

---

## ⚠️ Limitaciones conocidas

- **No elimina nada**, por diseño. Si buscas un limpiador automático, esta no es la herramienta.
- **Windows es la plataforma más probada.** Las implementaciones de macOS y Linux son más recientes y pueden tener casos no cubiertos.
- Los tamaños son **lógicos** (los que informa el sistema de archivos), no el "tamaño en disco": los archivos comprimidos por NTFS/APFS, *sparse* o con enlaces duros pueden mostrar valores distintos a los del gestor de archivos.
- Los archivos de OneDrive que solo están en la nube **suman a los totales** con su tamaño lógico, aunque no ocupen espacio local; en Windows sí se excluyen de la búsqueda de duplicados. En macOS y Linux no se detectan marcadores de posición en la nube.
- La asociación de carpetas con programas es **heurística** (por nombre, editor o identificador): puede fallar con nombres muy genéricos o apps que guardan datos en rutas poco comunes.
- En Linux, los programas se descubren solo a través de entradas `.desktop`: los paquetes de línea de comandos sin entrada gráfica aparecen, como mucho, como "Detectado en disco". Los íconos SVG no se muestran.
- Sin permisos de administrador, algunas carpetas del sistema no se pueden leer y quedan fuera del total.
- Los resultados **no se guardan**: al cerrar la app hay que volver a escanear.
- La interfaz está **solo en español**.
- En la build `--release` de Windows puede aparecer una **ventana de consola** junto a la app, porque no se declara `#![windows_subsystem = "windows"]` en `main.rs`.

---

## 🔮 Ideas para el futuro

- [ ] Enviar archivos a la **Papelera de reciclaje** con confirmación explícita.
- [ ] Ocultar la consola en release con `#![windows_subsystem = "windows"]`.
- [ ] **Mapa de árbol** (*treemap*) interactivo del disco.
- [ ] Exportar resultados a **CSV / JSON**.
- [ ] Guardar y **comparar escaneos** para ver qué creció.
- [ ] Mostrar el **tamaño real en disco** además del lógico.
- [ ] Detectar cachés conocidas (navegadores, `npm`, `pip`, `cargo`, `Temp`) como candidatas a limpiar.
- [ ] Detectar archivos solo en la nube (iCloud, Dropbox…) en macOS y Linux.
- [ ] Soportar íconos SVG de aplicaciones en Linux.
- [ ] Interfaz multilenguaje (español / inglés).
- [ ] Binarios precompilados por plataforma (GitHub Releases), instalador y publicación en **winget** / **Homebrew**.

---

## 🤝 Contribuir

¡Las contribuciones son bienvenidas!

1. Haz un **fork** del repositorio.
2. Crea una rama: `git checkout -b feature/mi-mejora`
3. Haz tus cambios y verifica que todo pase:
   ```bash
   cargo fmt
   cargo clippy
   cargo test
   ```
4. Haz commit: `git commit -m "Añade mi mejora"`
5. Sube la rama: `git push origin feature/mi-mejora`
6. Abre un **Pull Request** explicando qué cambia y por qué.

**Pautas sugeridas:**

- **Respeta la filosofía de solo lectura:** cualquier acción destructiva debe pedir confirmación explícita y preferir la Papelera.
- No bloquees el hilo de la interfaz: el trabajo pesado va en `spawn_blocking` / `rayon`.
- **Aísla el código específico de cada sistema** con `#[cfg(windows)]`, `#[cfg(target_os = "macos")]` o `#[cfg(target_os = "linux")]`, y procura no romper la compilación de las demás plataformas.
- Mantén los textos de la interfaz en español y documenta en este README cualquier umbral nuevo.

---

## 📄 Licencia

Distribuido bajo la Licencia **MIT**. Consulta el archivo [LICENSE](LICENSE) para más detalles.

*Copyright (c) 2026 Oscar M. Alvarez G.*

---

## 🙌 Créditos

- Proyecto creado por [**miusarname2**](https://github.com/miusarname2).
- Construido con 🦀 **Rust** y [**iced**](https://github.com/iced-rs/iced).

<div align="center">

**¿EspacioCleaner te ayudó a recuperar espacio? ¡Dale una ⭐ al repositorio!**

[github.com/miusarname2/EspacioCleaner](https://github.com/miusarname2/EspacioCleaner)

</div>