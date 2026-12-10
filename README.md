<div align="center">

# 🧹 EspacioCleaner

### *Descubre qué se está comiendo tu disco, sin borrar nada a escondidas*

Analizador de espacio en disco para **Windows**, escrito en **Rust**. Escanea una unidad o carpeta en paralelo y te muestra qué **programas**, **carpetas**, **tipos de archivo**, **duplicados** y **archivos pesados** ocupan tu espacio. Es **100 % de solo lectura**: la limpieza la decides y la haces tú.

![Plataforma](https://img.shields.io/badge/plataforma-Windows%2010%20%2F%2011-0078d6)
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
4. [Requisitos](#-requisitos)
5. [Instalación y compilación](#-instalación-y-compilación)
6. [Cómo usarlo](#-cómo-usarlo)
7. [Las tres vistas de resultados](#-las-tres-vistas-de-resultados)
8. [Cómo funciona por dentro](#-cómo-funciona-por-dentro)
9. [Estructura del proyecto](#-estructura-del-proyecto)
10. [Personalización](#-personalización)
11. [Pruebas](#-pruebas)
12. [Solución de problemas](#-solución-de-problemas)
13. [Limitaciones conocidas](#-limitaciones-conocidas)
14. [Ideas para el futuro](#-ideas-para-el-futuro)
15. [Contribuir](#-contribuir)
16. [Licencia](#-licencia)

---

## 🔍 ¿Qué es EspacioCleaner?

**EspacioCleaner** es una aplicación de escritorio que responde a la pregunta de siempre: *¿dónde se fue mi espacio?*

En lugar de una lista plana de carpetas, organiza el resultado en tres vistas pensadas para tomar decisiones:

- **Programas y software:** cuánto ocupa *de verdad* cada aplicación, sumando su carpeta de instalación **y** sus datos en `AppData`, `ProgramData` y cachés.
- **Carpetas y tipos:** navegador de carpetas por tamaño, distribución por tipo de archivo y una lista dedicada de todos tus PDFs.
- **Duplicados y pesados:** archivos idénticos (verificados byte a byte con **BLAKE3**), archivos con nombres parecidos (`informe (1).pdf`, `informe_final.pdf`…) y los archivos más grandes del disco.

> 🛡️ **Filosofía: limpieza 100 % manual y segura.** EspacioCleaner **nunca borra, mueve ni modifica** archivos. Cada resultado tiene un botón para abrirlo en el Explorador de Windows, y ahí decides tú.

> Repositorio: <https://github.com/miusarname2/EspacioCleaner>

---

## ✨ Características

- 💽 **Detección automática de unidades** locales y extraíbles, con espacio usado, libre y total.
- 📂 **Escaneo de cualquier carpeta** mediante el selector nativo de Windows o escribiendo la ruta.
- ⚡ **Escaneo paralelo** con `rayon`, sin privilegios de administrador.
- ⏱️ **Progreso en vivo** (archivos, carpetas, bytes y ruta actual) y **botón para cancelar** en cualquier momento.
- 🧩 **Inventario de programas** a partir del registro de Windows, con su **ícono real** extraído del ejecutable.
- 🛠️ **Detección de software "invisible":** apps portables, herramientas de desarrollo (`.cargo`, `.rustup`, `.gradle`, `.docker`…), bibliotecas de juegos y carpetas grandes de `AppData`.
- 🗂️ **8 categorías de archivo:** PDF, documentos, videos, imágenes, audio, instaladores/comprimidos, código/datos y otros.
- 👯 **Duplicados exactos** en tres fases (tamaño → hash parcial → hash completo BLAKE3).
- 🔤 **Nombres similares:** agrupa copias y versiones como `foto - copia.jpg`, `foto (2).jpg` o `foto_v3.jpg`.
- 🐘 **Top de archivos pesados** (≥ 10 MB) con filtros: todos, PDF, videos, instaladores/ZIP.
- 🔎 **Buscadores** en programas, PDFs y archivos pesados.
- 🪟 **Integración con el Explorador:** abre carpetas o resalta el archivo exacto.
- 🌗 **Tema claro y oscuro.**
- 🔒 **Solo lectura:** ningún archivo se toca.

---

## 🖼️ Capturas

<!-- Sustituye estas rutas por tus capturas reales (por ejemplo, en una carpeta docs/) -->

| Inicio | Programas | Duplicados |
|--------|-----------|------------|
| ![Pantalla de inicio](docs/inicio.png) | ![Programas](docs/programas.png) | ![Duplicados](docs/duplicados.png) |

---

## 🧰 Requisitos

| Requisito | Detalle |
|-----------|---------|
| Sistema operativo | **Windows 10 / 11** (usa APIs Win32 y el registro; no compila en Linux ni macOS) |
| Rust | Toolchain estable con soporte para la **edición 2024** (Rust **1.85** o superior) |
| Compilador C/C++ | **MSVC Build Tools** (target `x86_64-pc-windows-msvc`, el predeterminado de `rustup` en Windows) |
| Permisos | Usuario normal; **no** requiere administrador |

### Dependencias principales

| Crate | Para qué se usa |
|-------|-----------------|
| [`iced`](https://github.com/iced-rs/iced) `0.14` | Interfaz gráfica (con `image`, `svg` y `tokio`) |
| [`tokio`](https://tokio.rs/) | Tareas en segundo plano para no congelar la interfaz |
| [`rayon`](https://github.com/rayon-rs/rayon) | Escaneo y hashing en paralelo |
| [`blake3`](https://github.com/BLAKE3-team/BLAKE3) | Hash rápido para verificar duplicados |
| [`winreg`](https://github.com/gentoo90/winreg-rs) | Lectura de programas instalados desde el registro |
| [`windows`](https://github.com/microsoft/windows-rs) | Unidades, espacio en disco y extracción de íconos (Win32) |
| [`rfd`](https://github.com/PolyMeilex/rfd) | Selector nativo de carpetas |

---

## 📥 Instalación y compilación

### 1. Instalar Rust (si no lo tienes)

Descarga **rustup** desde <https://rustup.rs> y acepta la instalación de las **Visual Studio Build Tools** cuando te lo pida.

```powershell
rustc --version   # debe ser 1.85 o superior
```

### 2. Clonar el repositorio

```powershell
git clone https://github.com/miusarname2/EspacioCleaner.git
cd EspacioCleaner
```

### 3. Ejecutar

```powershell
# Modo desarrollo
cargo run

# Modo optimizado (recomendado: el escaneo es mucho más rápido)
cargo run --release
```

### 4. Generar el ejecutable

```powershell
cargo build --release
```

El binario queda en `target\release\EspacioCleaner.exe` y se puede copiar a cualquier carpeta: no necesita instalación.

> ⚠️ Compila **siempre en `--release`** para escanear discos completos. En modo debug el escaneo y el hashing son varias veces más lentos.

---

## 🚀 Cómo usarlo

1. **Abre la aplicación.** Verás las unidades detectadas con su espacio usado y libre.
2. **Elige qué analizar:** haz clic en una unidad, pulsa **Elegir otra carpeta** o escribe la ruta a mano.
3. Pulsa **Iniciar escaneo rápido** y sigue el progreso en vivo. Puedes **Cancelar escaneo** cuando quieras.
4. Revisa los resultados en las **tres pestañas**.
5. Cuando encuentres algo que sobra, usa **Ver en Explorador** / **Abrir carpeta** y elimínalo tú mismo (o desinstala el programa desde *Configuración → Aplicaciones*).
6. Usa **Reescanear ahora** para comprobar cuánto espacio recuperaste, o **Nuevo escaneo** para analizar otra ruta.

### Resumen de controles

| Acción | Resultado |
|--------|-----------|
| Clic en una unidad | La selecciona como destino del análisis |
| **Elegir otra carpeta** | Abre el selector nativo de Windows |
| **Iniciar escaneo rápido** | Comienza el análisis en paralelo |
| **Cancelar escaneo** | Detiene el análisis sin esperar a que termine |
| Clic en un programa | Despliega sus carpetas (instalación, datos, caché…) |
| **Ver en Explorador** | Abre el Explorador con el archivo resaltado |
| Botón de tema | Alterna entre modo claro y oscuro |

---

## 🗂️ Las tres vistas de resultados

Encima de las pestañas hay un resumen con el **tamaño total analizado**, el número de **apps**, el peso de **PDFs y documentos**, el **espacio recuperable por duplicados** y las **carpetas sin permiso** que se omitieron.

### 🧩 Programas y software

Cada programa aparece con su ícono, editor, versión, tamaño total y proporción del disco. Al desplegarlo se ve **dónde** vive cada parte:

| Rol de la carpeta | Ubicación típica |
|-------------------|------------------|
| Instalación | `Program Files` / `Program Files (x86)` |
| Datos locales y caché | `AppData\Local` |
| Configuración y perfil | `AppData\Roaming` |
| Datos auxiliares | `AppData\LocalLow` |
| Datos compartidos | `ProgramData` |
| Biblioteca de juegos / partidas guardadas | Carpetas de juegos detectadas |

Los programas que no están en el registro (portables, herramientas de desarrollo, carpetas `.algo` de tu perfil) aparecen como **"Detectado en disco"**.

### 📁 Carpetas y tipos

| Subpestaña | Qué muestra |
|------------|-------------|
| **Explorar carpetas** | Navegación por niveles, ordenada por tamaño, con accesos directos a Descargas, Documentos, Escritorio, Videos, Imágenes, Música, OneDrive y AppData |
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
    C --> E[Clasificación de programas<br/>registro + AppData + íconos]
    D --> F[Duplicados<br/>tamaño → hash parcial → BLAKE3]
    D --> G[Nombres similares<br/>normalización]
    E --> H[Interfaz iced]
    F --> H
    G --> H
```

### Escaneo

- Recorre el árbol con `std::fs::read_dir` y **paraleliza con `rayon`** las subcarpetas hasta 5 niveles de profundidad; más abajo continúa de forma secuencial para no saturar el sistema.
- **Nunca sigue enlaces simbólicos ni *junctions*** de Windows, lo que evita bucles y tamaños contados dos veces.
- Las carpetas sin permiso de lectura se **omiten y se cuentan** (`carpetas sin permiso`) en vez de detener el análisis.
- El progreso se comparte con contadores atómicos y la interfaz lo consulta cada **120 ms**, así que la ventana nunca se congela.
- La cancelación es cooperativa: cada hilo revisa la bandera y se detiene en cuanto puede.

### Programas

1. Lee las claves `Uninstall` del registro (`HKLM` de 64 y 32 bits, y `HKCU`).
2. Descarta componentes del sistema, actualizaciones, hotfixes y entradas hijas.
3. Asocia a cada programa su carpeta de instalación y, por coincidencia de nombre y editor, sus carpetas en `AppData` y `ProgramData`, evitando que una carpeta se asigne a dos programas.
4. Recoge las carpetas de software no reclamadas (apps portables, juegos, herramientas de desarrollo).
5. Extrae el ícono del ejecutable (`DisplayIcon` o el `.exe` más representativo) y lo convierte a RGBA.

### Duplicados exactos

1. Solo considera archivos de **512 KB o más**, fuera de `Windows`, `WinSxS`, `$Recycle.Bin` y `System Volume Information`, y **sin incluir marcadores de posición en la nube** (por ejemplo, archivos de OneDrive no descargados), para no forzar su descarga.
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
| Grupos de duplicados exactos | Máximo 250 |
| Grupos de nombres similares | Máximo 200 |

---

## 🧱 Estructura del proyecto

```
EspacioCleaner
├── Cargo.toml
└── src
    ├── main.rs          # Aplicación iced: estado, mensajes, vistas y pestañas
    ├── scanner.rs       # Unidades (Win32) y escaneo recursivo en paralelo
    ├── apps.rs          # Programas del registro, asociación de carpetas y armado del resultado
    ├── duplicates.rs    # Duplicados exactos (BLAKE3) y nombres similares
    ├── icons.rs         # Extracción de íconos de .exe / .dll / .ico a RGBA
    ├── icons_svg.rs     # Íconos SVG de la interfaz y logo de la ventana
    ├── explorer.rs      # Abrir carpetas y resaltar archivos en el Explorador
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
| Rutas excluidas de duplicados | `is_system_excluded_for_dups` en `scanner.rs` |
| Extensiones de cada categoría | `FileCategory::from_extension` en `model.rs` |
| Colores de los temas | `styles.rs` |
| Tamaño inicial y mínimo de la ventana | `window::Settings` en `main()` |
| Frecuencia de refresco del progreso | `Duration::from_millis(120)` en `main.rs` |

---

## 🧪 Pruebas

```powershell
cargo test
```

Incluye pruebas de:

- Formato de tamaños y números (`format_bytes`, `format_count`).
- Clasificación de extensiones por categoría.
- Detección de unidades.
- Escaneo de una carpeta temporal (conteo de archivos, bytes y PDFs).
- Detección de duplicados exactos y nombres similares.

---

## 🩺 Solución de problemas

| Problema | Posible solución |
|----------|------------------|
| No compila en Linux / macOS | Es normal: el proyecto depende de APIs exclusivas de Windows. |
| Error `link.exe not found` | Instala las **Visual Studio Build Tools** con la carga de trabajo *Desarrollo para el escritorio con C++*. |
| Error sobre la edición 2024 | Actualiza Rust: `rustup update stable`. |
| El escaneo es muy lento | Compila con `--release`. Los discos mecánicos (HDD) también son bastante más lentos que los SSD. |
| Muchas "carpetas sin permiso" | Es esperado sin administrador: son carpetas protegidas del sistema o de otros usuarios. |
| Un programa sale con tamaño pequeño o incompleto | Su carpeta puede no coincidir por nombre; revisa la sección "Detectado en disco" o explora sus carpetas a mano. |
| Un programa aparece sin ícono | Su ejecutable no se encontró o no tiene ícono; se muestra una insignia genérica. |
| No aparecen duplicados que sé que existen | Revisa que pesen ≥ 512 KB, que no estén en carpetas del sistema y que no sean archivos de OneDrive solo en la nube. |
| Se abre una consola junto a la ventana | Ver [Limitaciones conocidas](#-limitaciones-conocidas). |

---

## ⚠️ Limitaciones conocidas

- **Solo Windows.** No hay soporte para Linux ni macOS.
- **No elimina nada**, por diseño. Si buscas un limpiador automático, esta no es la herramienta.
- Los tamaños son **lógicos** (los que informa el sistema de archivos), no el "tamaño en disco": los archivos comprimidos por NTFS, *sparse* o con enlaces duros pueden mostrar valores distintos a los del Explorador.
- Los archivos de OneDrive que solo están en la nube **suman a los totales** con su tamaño lógico, aunque no ocupen espacio local; sí se excluyen de la búsqueda de duplicados.
- La asociación de carpetas con programas es **heurística** (por nombre y editor): puede fallar con nombres muy genéricos o apps que guardan datos en rutas poco comunes.
- Sin permisos de administrador, algunas carpetas del sistema no se pueden leer y quedan fuera del total.
- Los resultados **no se guardan**: al cerrar la app hay que volver a escanear.
- La interfaz está **solo en español**.
- En la build `--release` puede aparecer una **ventana de consola** junto a la app, porque no se declara `#![windows_subsystem = "windows"]` en `main.rs`.

---

## 🔮 Ideas para el futuro

- [ ] Enviar archivos a la **Papelera de reciclaje** con confirmación explícita.
- [ ] Ocultar la consola en release con `#![windows_subsystem = "windows"]`.
- [ ] **Mapa de árbol** (*treemap*) interactivo del disco.
- [ ] Exportar resultados a **CSV / JSON**.
- [ ] Guardar y **comparar escaneos** para ver qué creció.
- [ ] Mostrar el **tamaño real en disco** además del lógico.
- [ ] Detectar cachés conocidas (navegadores, `npm`, `pip`, `cargo`, `Temp`) como candidatas a limpiar.
- [ ] Interfaz multilenguaje (español / inglés).
- [ ] Instalador y publicación en **winget**.

---

## 🤝 Contribuir

¡Las contribuciones son bienvenidas!

1. Haz un **fork** del repositorio.
2. Crea una rama: `git checkout -b feature/mi-mejora`
3. Haz tus cambios y verifica que todo pase:
   ```powershell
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