use crate::model::{CacheCategory, FileCategory};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    Es,
    EnGb,
    Zh,
    Ru,
    It,
    Ja,
}

impl Language {
    pub const ALL: [Language; 6] = [
        Language::Es,
        Language::EnGb,
        Language::Zh,
        Language::Ru,
        Language::It,
        Language::Ja,
    ];
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Language::Es => write!(f, "Español"),
            Language::EnGb => write!(f, "English (UK)"),
            Language::Zh => write!(f, "简体中文"),
            Language::Ru => write!(f, "Русский"),
            Language::It => write!(f, "Italiano"),
            Language::Ja => write!(f, "日本語"),
        }
    }
}

pub struct Strings {
    pub app_subtitle: &'static str,
    pub read_only_badge: &'static str,
    pub light_mode: &'static str,
    pub dark_mode: &'static str,
    pub setup_heading: &'static str,
    pub setup_subtitle: &'static str,
    pub local_drives_title: &'static str,
    pub selected_path_label: &'static str,
    pub choose_other_folder: &'static str,
    pub analysis_target: &'static str,
    pub read_only_title: &'static str,
    pub read_only_desc: &'static str,
    pub programs_caches_title: &'static str,
    pub programs_caches_desc: &'static str,
    pub dups_pdfs_title: &'static str,
    pub dups_pdfs_desc: &'static str,
    pub start_fast_scan: &'static str,
    pub scanning_subtitle: &'static str,
    pub scan_progress: &'static str,
    pub files_read: &'static str,
    pub folders_checked: &'static str,
    pub accumulated_size: &'static str,
    pub current_inspected_path: &'static str,
    pub elapsed_time: &'static str,
    pub cancel_scan: &'static str,
    pub scan_cancelled: &'static str,
    pub scan_failed: &'static str,
    pub new_scan: &'static str,
    pub rescan_now: &'static str,
    pub export_csv: &'static str,
    pub export_json: &'static str,
    pub kpi_analysed_space: &'static str,
    pub kpi_programs_detected: &'static str,
    pub kpi_programs_sub: &'static str,
    pub kpi_pdfs_docs: &'static str,
    pub kpi_exact_dups: &'static str,
    pub tab_folders_types: &'static str,
    pub search_program_placeholder: &'static str,
    pub col_program_origin: &'static str,
    pub col_disk_proportion: &'static str,
    pub col_size: &'static str,
    pub col_folders: &'static str,
    pub no_programs_match: &'static str,
    pub open_folder: &'static str,
    pub installed_app: &'static str,
    pub detected_on_disk: &'static str,
    pub subtab_explore_folders: &'static str,
    pub subtab_dist_by_type: &'static str,
    pub go_up_level: &'static str,
    pub search_pdf_placeholder: &'static str,
    pub no_exact_dups: &'static str,
    pub verified_blake3: &'static str,
    pub no_similar_files: &'static str,
    pub filter_all: &'static str,
    pub filter_only_pdf: &'static str,
    pub filter_videos: &'static str,
    pub filter_installers_zip: &'static str,
    pub filter_name_path_placeholder: &'static str,
    pub open_in_manager: &'static str,
    pub reveal_in_manager: &'static str,
    pub open_short: &'static str,
    pub see_pdf_list: &'static str,
    pub on_disk_prefix: &'static str,
    pub logical_prefix: &'static str,
    pub caches_header_desc: &'static str,
    pub no_caches_found: &'static str,
    pub cache_all: &'static str,
    pub cache_browser: &'static str,
    pub cache_packages: &'static str,
    pub cache_temp: &'static str,
    pub exported_ok: &'static str,
    pub export_err: &'static str,
}

impl Language {
    pub fn s(self) -> Strings {
        match self {
            // IMPORTANT: Spanish strings preserved untouched!
            Language::Es => Strings {
                app_subtitle: "Limpieza 100% manual y segura",
                read_only_badge: "Solo lectura",
                light_mode: "Modo claro",
                dark_mode: "Modo oscuro",
                setup_heading: "¿Qué unidad o carpeta quieres analizar?",
                setup_subtitle: "Visualiza qué programas, carpetas y archivos ocupan tu espacio. El escaneo es de solo lectura y nunca elimina nada sin tu confirmación.",
                local_drives_title: "Unidades locales detectadas",
                selected_path_label: "Ruta seleccionada para analizar",
                choose_other_folder: "Elegir otra carpeta",
                analysis_target: "Destino del análisis",
                read_only_title: "Modo solo lectura",
                read_only_desc: "No borra ni mueve archivos automáticamente.",
                programs_caches_title: "Programas y cachés",
                programs_caches_desc: "Identifica carpetas reales de cada software.",
                dups_pdfs_title: "Duplicados y PDFs",
                dups_pdfs_desc: "Agrupa copias exactas y documentos pesados.",
                start_fast_scan: "Iniciar escaneo rápido",
                scanning_subtitle: "Leyendo archivos en paralelo sin privilegios de administrador. Las carpetas protegidas del sistema se omiten automáticamente.",
                scan_progress: "Progreso del análisis",
                files_read: "Archivos leídos",
                folders_checked: "Carpetas revisadas",
                accumulated_size: "Tamaño acumulado",
                current_inspected_path: "Ruta inspeccionada actualmente",
                elapsed_time: "Tiempo transcurrido",
                cancel_scan: "Cancelar escaneo",
                scan_cancelled: "Escaneo cancelado por el usuario.",
                scan_failed: "El escaneo no produjo resultados o fue cancelado.",
                new_scan: "Nuevo escaneo",
                rescan_now: "Reescanear ahora",
                export_csv: "Exportar CSV",
                export_json: "Exportar JSON",
                kpi_analysed_space: "Espacio analizado",
                kpi_programs_detected: "Programas detectados",
                kpi_programs_sub: "Ordenados de mayor a menor peso",
                kpi_pdfs_docs: "PDFs y documentos",
                kpi_exact_dups: "Duplicados exactos",
                tab_folders_types: "Carpetas y tipos",
                search_program_placeholder: "Buscar programa o carpeta (ej. Chrome, Docker, npm...)",
                col_program_origin: "Programa / Origen",
                col_disk_proportion: "Proporción del disco",
                col_size: "Tamaño",
                col_folders: "Carpetas",
                no_programs_match: "No se encontraron programas que coincidan con tu búsqueda.",
                open_folder: "Abrir carpeta",
                installed_app: "Aplicación instalada",
                detected_on_disk: "Detectado en disco",
                subtab_explore_folders: "Explorar carpetas",
                subtab_dist_by_type: "Distribución por tipo de archivo",
                go_up_level: "Subir nivel",
                search_pdf_placeholder: "Buscar archivo PDF...",
                no_exact_dups: "No se detectaron archivos idénticos repetidos (>= 512 KB).",
                verified_blake3: "Verificados con hash BLAKE3",
                no_similar_files: "No se detectaron archivos con nombres similares o versiones repetidas (>= 512 KB).",
                filter_all: "Todos",
                filter_only_pdf: "Solo PDF",
                filter_videos: "Videos",
                filter_installers_zip: "Instaladores / ZIP",
                filter_name_path_placeholder: "Filtrar por nombre o ruta...",
                open_in_manager: {
                    #[cfg(windows)]
                    { "Abrir en Explorador" }
                    #[cfg(target_os = "macos")]
                    { "Abrir en Finder" }
                    #[cfg(not(any(windows, target_os = "macos")))]
                    { "Abrir carpeta" }
                },
                reveal_in_manager: {
                    #[cfg(windows)]
                    { "Ver en Explorador" }
                    #[cfg(target_os = "macos")]
                    { "Ver en Finder" }
                    #[cfg(not(any(windows, target_os = "macos")))]
                    { "Ver en carpeta" }
                },
                open_short: "Abrir",
                see_pdf_list: "Ver lista de PDFs",
                on_disk_prefix: "En disco:",
                logical_prefix: "Lógico:",
                caches_header_desc: "Cachés conocidas de navegadores, gestores de paquetes y archivos temporales listas para revisar y limpiar manualmente.",
                no_caches_found: "No se detectaron cachés conocidas (>= 1 MB) en la ruta analizada.",
                cache_all: "Todas",
                cache_browser: "Navegadores",
                cache_packages: "Paquetes / Dev",
                cache_temp: "Temporales",
                exported_ok: "Reporte exportado en:",
                export_err: "No se pudo guardar el reporte:",
            },
            Language::EnGb => Strings {
                app_subtitle: "100% manual & safe cleanup",
                read_only_badge: "Read-only",
                light_mode: "Light mode",
                dark_mode: "Dark mode",
                setup_heading: "Which drive or folder would you like to analyse?",
                setup_subtitle: "Visualise which programmes, folders and files occupy your storage. Scanning is strictly read-only and never deletes anything without your confirmation.",
                local_drives_title: "Detected local drives",
                selected_path_label: "Selected path to analyse",
                choose_other_folder: "Choose another folder",
                analysis_target: "Analysis target",
                read_only_title: "Read-only mode",
                read_only_desc: "Never deletes or moves files automatically.",
                programs_caches_title: "Programmes & caches",
                programs_caches_desc: "Identifies real folders for each piece of software.",
                dups_pdfs_title: "Duplicates & PDFs",
                dups_pdfs_desc: "Groups exact copies and heavy documents.",
                start_fast_scan: "Start quick scan",
                scanning_subtitle: "Reading files in parallel without administrator privileges. Protected system folders are automatically skipped.",
                scan_progress: "Analysis progress",
                files_read: "Files read",
                folders_checked: "Folders checked",
                accumulated_size: "Accumulated size",
                current_inspected_path: "Currently inspected path",
                elapsed_time: "Elapsed time",
                cancel_scan: "Cancel scan",
                scan_cancelled: "Scan cancelled by user.",
                scan_failed: "The scan produced no results or was cancelled.",
                new_scan: "New scan",
                rescan_now: "Rescan now",
                export_csv: "Export CSV",
                export_json: "Export JSON",
                kpi_analysed_space: "Analysed space",
                kpi_programs_detected: "Detected programmes",
                kpi_programs_sub: "Ordered from largest to smallest",
                kpi_pdfs_docs: "PDFs & documents",
                kpi_exact_dups: "Exact duplicates",
                tab_folders_types: "Folders & types",
                search_program_placeholder: "Search programme or folder (e.g. Chrome, Docker, npm...)",
                col_program_origin: "Programme / Source",
                col_disk_proportion: "Drive share",
                col_size: "Size",
                col_folders: "Folders",
                no_programs_match: "No programmes matched your search.",
                open_folder: "Open folder",
                installed_app: "Installed application",
                detected_on_disk: "Detected on disc",
                subtab_explore_folders: "Browse folders",
                subtab_dist_by_type: "Breakdown by file type",
                go_up_level: "Up a level",
                search_pdf_placeholder: "Search PDF file...",
                no_exact_dups: "No identical duplicate files detected (>= 512 KB).",
                verified_blake3: "Verified with BLAKE3 hash",
                no_similar_files: "No files with similar names or repeated versions detected (>= 512 KB).",
                filter_all: "All",
                filter_only_pdf: "PDF only",
                filter_videos: "Videos",
                filter_installers_zip: "Installers / ZIP",
                filter_name_path_placeholder: "Filter by name or path...",
                open_in_manager: {
                    #[cfg(windows)]
                    { "Open in Explorer" }
                    #[cfg(target_os = "macos")]
                    { "Open in Finder" }
                    #[cfg(not(any(windows, target_os = "macos")))]
                    { "Open folder" }
                },
                reveal_in_manager: {
                    #[cfg(windows)]
                    { "Show in Explorer" }
                    #[cfg(target_os = "macos")]
                    { "Show in Finder" }
                    #[cfg(not(any(windows, target_os = "macos")))]
                    { "Show in folder" }
                },
                open_short: "Open",
                see_pdf_list: "View PDF list",
                on_disk_prefix: "On disc:",
                logical_prefix: "Logical:",
                caches_header_desc: "Known browser, package manager and temporary caches ready for manual review and cleanup.",
                no_caches_found: "No known caches (>= 1 MB) were found in the analysed path.",
                cache_all: "All",
                cache_browser: "Browsers",
                cache_packages: "Packages / Dev",
                cache_temp: "Temporary",
                exported_ok: "Report exported to:",
                export_err: "Could not save report:",
            },
            Language::Zh => Strings {
                app_subtitle: "100% 手动安全清理",
                read_only_badge: "只读模式",
                light_mode: "浅色模式",
                dark_mode: "深色模式",
                setup_heading: "您想分析哪个驱动器或文件夹？",
                setup_subtitle: "直观查看哪些程序、文件夹和文件占用了您的存储空间。扫描仅以只读方式进行，未经您的确认绝不会删除任何内容。",
                local_drives_title: "检测到的本地驱动器",
                selected_path_label: "已选择要分析的路径",
                choose_other_folder: "选择其他文件夹",
                analysis_target: "分析目标",
                read_only_title: "只读模式",
                read_only_desc: "不会自动删除或移动任何文件。",
                programs_caches_title: "程序与缓存",
                programs_caches_desc: "识别每个软件的真实安装和数据文件夹。",
                dups_pdfs_title: "重复文件与 PDF",
                dups_pdfs_desc: "归类完全相同的副本与大型文档。",
                start_fast_scan: "开始快速扫描",
                scanning_subtitle: "正在无需管理员权限的情况下并行读取文件，受保护的系统文件夹将自动跳过。",
                scan_progress: "分析进度",
                files_read: "已读取文件",
                folders_checked: "已检查文件夹",
                accumulated_size: "累计大小",
                current_inspected_path: "当前检查路径",
                elapsed_time: "已用时间",
                cancel_scan: "取消扫描",
                scan_cancelled: "用户已取消扫描。",
                scan_failed: "扫描未产生结果或已被取消。",
                new_scan: "新建扫描",
                rescan_now: "立即重新扫描",
                export_csv: "导出 CSV",
                export_json: "导出 JSON",
                kpi_analysed_space: "已分析空间",
                kpi_programs_detected: "检测到的程序",
                kpi_programs_sub: "按占用空间从大到小排序",
                kpi_pdfs_docs: "PDF 与文档",
                kpi_exact_dups: "完全重复文件",
                tab_folders_types: "文件夹与类型",
                search_program_placeholder: "搜索程序或文件夹（例如 Chrome、Docker、npm...）",
                col_program_origin: "程序 / 来源",
                col_disk_proportion: "磁盘占比",
                col_size: "大小",
                col_folders: "文件夹",
                no_programs_match: "未找到匹配您搜索的程序。",
                open_folder: "打开文件夹",
                installed_app: "已安装应用",
                detected_on_disk: "在磁盘中检测到",
                subtab_explore_folders: "浏览文件夹",
                subtab_dist_by_type: "按文件类型分布",
                go_up_level: "返回上一级",
                search_pdf_placeholder: "搜索 PDF 文件...",
                no_exact_dups: "未检测到完全相同的重复文件（>= 512 KB）。",
                verified_blake3: "已通过 BLAKE3 哈希校验",
                no_similar_files: "未检测到名称相似或重复版本的文件（>= 512 KB）。",
                filter_all: "全部",
                filter_only_pdf: "仅 PDF",
                filter_videos: "视频",
                filter_installers_zip: "安装包 / ZIP",
                filter_name_path_placeholder: "按名称或路径筛选...",
                open_in_manager: "在文件管理器中打开",
                reveal_in_manager: "在文件夹中显示",
                open_short: "打开",
                see_pdf_list: "查看 PDF 列表",
                on_disk_prefix: "磁盘占用:",
                logical_prefix: "逻辑大小:",
                caches_header_desc: "已识别浏览器、包管理器及系统临时缓存，方便您手动检查和清理。",
                no_caches_found: "在分析路径中未检测到已知缓存（>= 1 MB）。",
                cache_all: "全部",
                cache_browser: "浏览器",
                cache_packages: "包管理 / 开发",
                cache_temp: "临时文件",
                exported_ok: "报告已导出至:",
                export_err: "无法保存报告:",
            },
            Language::Ru => Strings {
                app_subtitle: "100% ручная и безопасная очистка",
                read_only_badge: "Только чтение",
                light_mode: "Светлая тема",
                dark_mode: "Тёмная тема",
                setup_heading: "Какой диск или папку вы хотите проанализировать?",
                setup_subtitle: "Узнайте, какие программы, папки и файлы занимают место. Сканирование выполняется только для чтения и никогда ничего не удаляет без вашего участия.",
                local_drives_title: "Обнаруженные локальные диски",
                selected_path_label: "Выбранный путь для анализа",
                choose_other_folder: "Выбрать другую папку",
                analysis_target: "Цель анализа",
                read_only_title: "Режим только чтения",
                read_only_desc: "Файлы не удаляются и не перемещаются автоматически.",
                programs_caches_title: "Программы и кэши",
                programs_caches_desc: "Определяет реальные папки каждой программы.",
                dups_pdfs_title: "Дубликаты и PDF",
                dups_pdfs_desc: "Группирует точные копии и крупные документы.",
                start_fast_scan: "Начать быстрое сканирование",
                scanning_subtitle: "Параллельное чтение файлов без прав администратора. Защищённые системные папки автоматически пропускаются.",
                scan_progress: "Прогресс анализа",
                files_read: "Прочитано файлов",
                folders_checked: "Проверено папок",
                accumulated_size: "Накопленный объём",
                current_inspected_path: "Текущий проверяемый путь",
                elapsed_time: "Прошло времени",
                cancel_scan: "Отменить сканирование",
                scan_cancelled: "Сканирование отменено пользователем.",
                scan_failed: "Сканирование не дало результатов или было отменено.",
                new_scan: "Новое сканирование",
                rescan_now: "Пересканировать",
                export_csv: "Экспорт CSV",
                export_json: "Экспорт JSON",
                kpi_analysed_space: "Проанализировано",
                kpi_programs_detected: "Найдено программ",
                kpi_programs_sub: "Отсортировано по убыванию размера",
                kpi_pdfs_docs: "PDF и документы",
                kpi_exact_dups: "Точные дубликаты",
                tab_folders_types: "Папки и типы",
                search_program_placeholder: "Поиск программы или папки (напр. Chrome, Docker, npm...)",
                col_program_origin: "Программа / Источник",
                col_disk_proportion: "Доля диска",
                col_size: "Размер",
                col_folders: "Папки",
                no_programs_match: "Не найдено программ, соответствующих запросу.",
                open_folder: "Открыть папку",
                installed_app: "Установленное приложение",
                detected_on_disk: "Обнаружено на диске",
                subtab_explore_folders: "Обзор папок",
                subtab_dist_by_type: "Распределение по типам файлов",
                go_up_level: "На уровень вверх",
                search_pdf_placeholder: "Поиск PDF-файла...",
                no_exact_dups: "Идентичные повторяющиеся файлы (>= 512 КБ) не найдены.",
                verified_blake3: "Проверено хешем BLAKE3",
                no_similar_files: "Файлы с похожими именами (>= 512 КБ) не найдены.",
                filter_all: "Все",
                filter_only_pdf: "Только PDF",
                filter_videos: "Видео",
                filter_installers_zip: "Установщики / ZIP",
                filter_name_path_placeholder: "Фильтр по имени или пути...",
                open_in_manager: "Открыть в проводнике",
                reveal_in_manager: "Показать в папке",
                open_short: "Открыть",
                see_pdf_list: "Список PDF",
                on_disk_prefix: "На диске:",
                logical_prefix: "Логич.:",
                caches_header_desc: "Известные кэши браузеров, пакетных менеджеров и временные файлы для ручной проверки.",
                no_caches_found: "Известные кэши (>= 1 МБ) в выбранном пути не найдены.",
                cache_all: "Все",
                cache_browser: "Браузеры",
                cache_packages: "Пакеты / Dev",
                cache_temp: "Временные",
                exported_ok: "Отчёт сохранён в:",
                export_err: "Не удалось сохранить отчёт:",
            },
            Language::It => Strings {
                app_subtitle: "Pulizia 100% manuale e sicura",
                read_only_badge: "Sola lettura",
                light_mode: "Modalità chiara",
                dark_mode: "Modalità scura",
                setup_heading: "Quale unità o cartella vuoi analizzare?",
                setup_subtitle: "Visualizza quali programmi, cartelle e file occupano spazio. La scansione è di sola lettura e non elimina mai nulla senza la tua conferma.",
                local_drives_title: "Unità locali rilevate",
                selected_path_label: "Percorso selezionato da analizzare",
                choose_other_folder: "Scegli un'altra cartella",
                analysis_target: "Destinazione dell'analisi",
                read_only_title: "Modalità sola lettura",
                read_only_desc: "Non elimina né sposta file automaticamente.",
                programs_caches_title: "Programmi e cache",
                programs_caches_desc: "Identifica le cartelle reali di ogni software.",
                dups_pdfs_title: "Duplicati e PDF",
                dups_pdfs_desc: "Raggruppa copie esatte e documenti pesanti.",
                start_fast_scan: "Avvia scansione rapida",
                scanning_subtitle: "Lettura dei file in parallelo senza privilegi di amministratore. Le cartelle protette di sistema vengono ignorate automaticamente.",
                scan_progress: "Avanzamento analisi",
                files_read: "File letti",
                folders_checked: "Cartelle controllate",
                accumulated_size: "Dimensione accumulata",
                current_inspected_path: "Percorso attualmente esaminato",
                elapsed_time: "Tempo trascorso",
                cancel_scan: "Annulla scansione",
                scan_cancelled: "Scansione annullata dall'utente.",
                scan_failed: "La scansione non ha prodotto risultati o è stata annullata.",
                new_scan: "Nuova scansione",
                rescan_now: "Riscansiona ora",
                export_csv: "Esporta CSV",
                export_json: "Esporta JSON",
                kpi_analysed_space: "Spazio analizzato",
                kpi_programs_detected: "Programmi rilevati",
                kpi_programs_sub: "Ordinati dal più grande al più piccolo",
                kpi_pdfs_docs: "PDF e documenti",
                kpi_exact_dups: "Duplicati esatti",
                tab_folders_types: "Cartelle e tipi",
                search_program_placeholder: "Cerca programma o cartella (es. Chrome, Docker, npm...)",
                col_program_origin: "Programma / Origine",
                col_disk_proportion: "Quota del disco",
                col_size: "Dimensione",
                col_folders: "Cartelle",
                no_programs_match: "Nessun programma corrisponde alla ricerca.",
                open_folder: "Apri cartella",
                installed_app: "Applicazione installata",
                detected_on_disk: "Rilevato su disco",
                subtab_explore_folders: "Esplora cartelle",
                subtab_dist_by_type: "Distribuzione per tipo di file",
                go_up_level: "Livello superiore",
                search_pdf_placeholder: "Cerca file PDF...",
                no_exact_dups: "Nessun file identico duplicato rilevato (>= 512 KB).",
                verified_blake3: "Verificati con hash BLAKE3",
                no_similar_files: "Nessun file con nome simile o versione ripetuta rilevato (>= 512 KB).",
                filter_all: "Tutti",
                filter_only_pdf: "Solo PDF",
                filter_videos: "Video",
                filter_installers_zip: "Installer / ZIP",
                filter_name_path_placeholder: "Filtra per nome o percorso...",
                open_in_manager: "Apri nel gestore file",
                reveal_in_manager: "Mostra nella cartella",
                open_short: "Apri",
                see_pdf_list: "Vedi elenco PDF",
                on_disk_prefix: "Su disco:",
                logical_prefix: "Logica:",
                caches_header_desc: "Cache note di browser, gestori di pacchetti e file temporanei pronte per il controllo manuale.",
                no_caches_found: "Nessuna cache nota (>= 1 MB) trovata nel percorso analizzato.",
                cache_all: "Tutte",
                cache_browser: "Browser",
                cache_packages: "Pacchetti / Dev",
                cache_temp: "Temporanei",
                exported_ok: "Report esportato in:",
                export_err: "Impossibile salvare il report:",
            },
            Language::Ja => Strings {
                app_subtitle: "100% 手動で安全なクリーンアップ",
                read_only_badge: "読み取り専用",
                light_mode: "ライトモード",
                dark_mode: "ダークモード",
                setup_heading: "どのドライブまたはフォルダーを解析しますか？",
                setup_subtitle: "どのプログラムやフォルダー、ファイルが容量を使っているか可視化します。スキャンは読み取り専用で、確認なしに削除することはありません。",
                local_drives_title: "検出されたローカルドライブ",
                selected_path_label: "解析対象のパス",
                choose_other_folder: "別のフォルダーを選択",
                analysis_target: "解析対象",
                read_only_title: "読み取り専用モード",
                read_only_desc: "ファイルを自動的に削除・移動しません。",
                programs_caches_title: "プログラムとキャッシュ",
                programs_caches_desc: "各ソフトウェアの実際のフォルダーを特定します。",
                dups_pdfs_title: "重複ファイルと PDF",
                dups_pdfs_desc: "完全一致のコピーや大容量ドキュメントを整理します。",
                start_fast_scan: "クイックスキャンを開始",
                scanning_subtitle: "管理者権限なしで並列読み込みを行っています。保護されたシステムフォルダーは自動的にスキップされます。",
                scan_progress: "解析の進行状況",
                files_read: "読み込みファイル数",
                folders_checked: "確認済みフォルダー",
                accumulated_size: "合計サイズ",
                current_inspected_path: "現在検査中のパス",
                elapsed_time: "経過時間",
                cancel_scan: "スキャンを中止",
                scan_cancelled: "ユーザーによりスキャンが中止されました。",
                scan_failed: "スキャン結果がないか、中止されました。",
                new_scan: "新規スキャン",
                rescan_now: "再スキャン",
                export_csv: "CSV 出力",
                export_json: "JSON 出力",
                kpi_analysed_space: "解析済み容量",
                kpi_programs_detected: "検出プログラム",
                kpi_programs_sub: "容量の大きい順に並んでいます",
                kpi_pdfs_docs: "PDF とドキュメント",
                kpi_exact_dups: "完全一致の重複",
                tab_folders_types: "フォルダーと種類",
                search_program_placeholder: "プログラムやフォルダーを検索 (例: Chrome, Docker, npm...)",
                col_program_origin: "プログラム / 由来",
                col_disk_proportion: "ディスク比率",
                col_size: "サイズ",
                col_folders: "フォルダー",
                no_programs_match: "検索に一致するプログラムはありませんでした。",
                open_folder: "フォルダーを開く",
                installed_app: "インストール済みアプリ",
                detected_on_disk: "ディスク上で検出",
                subtab_explore_folders: "フォルダーを参照",
                subtab_dist_by_type: "ファイル種類別の内訳",
                go_up_level: "上の階層へ",
                search_pdf_placeholder: "PDF ファイルを検索...",
                no_exact_dups: "完全一致の重複ファイル (>= 512 KB) は見つかりませんでした。",
                verified_blake3: "BLAKE3 ハッシュで検証済み",
                no_similar_files: "類似名や重複バージョンのファイル (>= 512 KB) は見つかりませんでした。",
                filter_all: "すべて",
                filter_only_pdf: "PDF のみ",
                filter_videos: "動画",
                filter_installers_zip: "インストーラー / ZIP",
                filter_name_path_placeholder: "名前またはパスで絞り込み...",
                open_in_manager: "フォルダーを開く",
                reveal_in_manager: "場所を表示",
                open_short: "開く",
                see_pdf_list: "PDF 一覧を見る",
                on_disk_prefix: "ディスク上:",
                logical_prefix: "論理サイズ:",
                caches_header_desc: "ブラウザー、パッケージマネージャー、一時ファイルの既知キャッシュです。手動で確認・整理できます。",
                no_caches_found: "解析パス内に既知のキャッシュ (>= 1 MB) は見つかりませんでした。",
                cache_all: "すべて",
                cache_browser: "ブラウザー",
                cache_packages: "パッケージ / 開発",
                cache_temp: "一時ファイル",
                exported_ok: "レポートを保存しました:",
                export_err: "レポートを保存できませんでした:",
            },
        }
    }

    pub fn category_label(self, cat: FileCategory) -> &'static str {
        if self == Language::Es {
            return cat.label();
        }
        match (self, cat) {
            (Language::EnGb, FileCategory::Pdf) => "PDF files",
            (Language::EnGb, FileCategory::Documents) => "Documents (Word, Excel, TXT...)",
            (Language::EnGb, FileCategory::Videos) => "Videos & Films",
            (Language::EnGb, FileCategory::Images) => "Images & Photos",
            (Language::EnGb, FileCategory::Audio) => "Audio & Music",
            (Language::EnGb, FileCategory::InstallersAndArchives) => "Installers & Archives (.exe, .zip, .iso)",
            (Language::EnGb, FileCategory::CodeAndData) => "Code, Databases & Logs",
            (Language::EnGb, FileCategory::Other) => "Other files & resources",

            (Language::Zh, FileCategory::Pdf) => "PDF 文件",
            (Language::Zh, FileCategory::Documents) => "文档 (Word, Excel, TXT...)",
            (Language::Zh, FileCategory::Videos) => "视频与影片",
            (Language::Zh, FileCategory::Images) => "图片与照片",
            (Language::Zh, FileCategory::Audio) => "音频与音乐",
            (Language::Zh, FileCategory::InstallersAndArchives) => "安装包与压缩包 (.exe, .zip, .iso)",
            (Language::Zh, FileCategory::CodeAndData) => "代码、数据库与日志",
            (Language::Zh, FileCategory::Other) => "其他文件与资源",

            (Language::Ru, FileCategory::Pdf) => "Файлы PDF",
            (Language::Ru, FileCategory::Documents) => "Документы (Word, Excel, TXT...)",
            (Language::Ru, FileCategory::Videos) => "Видео и фильмы",
            (Language::Ru, FileCategory::Images) => "Изображения и фото",
            (Language::Ru, FileCategory::Audio) => "Аудио и музыка",
            (Language::Ru, FileCategory::InstallersAndArchives) => "Установщики и архивы (.exe, .zip, .iso)",
            (Language::Ru, FileCategory::CodeAndData) => "Код, базы данных и логи",
            (Language::Ru, FileCategory::Other) => "Прочие файлы и ресурсы",

            (Language::It, FileCategory::Pdf) => "File PDF",
            (Language::It, FileCategory::Documents) => "Documenti (Word, Excel, TXT...)",
            (Language::It, FileCategory::Videos) => "Video e film",
            (Language::It, FileCategory::Images) => "Immagini e foto",
            (Language::It, FileCategory::Audio) => "Audio e musica",
            (Language::It, FileCategory::InstallersAndArchives) => "Installer e archivi (.exe, .zip, .iso)",
            (Language::It, FileCategory::CodeAndData) => "Codice, database e log",
            (Language::It, FileCategory::Other) => "Altri file e risorse",

            (Language::Ja, FileCategory::Pdf) => "PDF ファイル",
            (Language::Ja, FileCategory::Documents) => "ドキュメント (Word, Excel, TXT...)",
            (Language::Ja, FileCategory::Videos) => "動画・ムービー",
            (Language::Ja, FileCategory::Images) => "画像・写真",
            (Language::Ja, FileCategory::Audio) => "オーディオ・音楽",
            (Language::Ja, FileCategory::InstallersAndArchives) => "インストーラーと圧縮 (.exe, .zip, .iso)",
            (Language::Ja, FileCategory::CodeAndData) => "コード・DB・ログ",
            (Language::Ja, FileCategory::Other) => "その他のファイル",

            (Language::Es, _) => cat.label(),
        }
    }

    pub fn cache_category_label(self, cat: CacheCategory) -> &'static str {
        let s = self.s();
        match cat {
            CacheCategory::Browser => s.cache_browser,
            CacheCategory::PackageManager => s.cache_packages,
            CacheCategory::Temporary => s.cache_temp,
        }
    }

    pub fn drives_available(self, n: usize) -> String {
        match self {
            Language::Es => format!("{} discos disponibles", n),
            Language::EnGb => format!("{} drives available", n),
            Language::Zh => format!("{} 个可用驱动器", n),
            Language::Ru => format!("Доступно дисков: {}", n),
            Language::It => format!("{} unità disponibili", n),
            Language::Ja => format!("{} 台のドライブが利用可能", n),
        }
    }

    pub fn free_space_suffix(self, free_str: &str) -> String {
        match self {
            Language::Es => format!("{} libres", free_str),
            Language::EnGb => format!("{} free", free_str),
            Language::Zh => format!("{} 可用", free_str),
            Language::Ru => format!("свободно {}", free_str),
            Language::It => format!("{} liberi", free_str),
            Language::Ja => format!("空き {}", free_str),
        }
    }

    pub fn scanning_target(self, target: &str) -> String {
        match self {
            Language::Es => format!("Escaneando {}", target),
            Language::EnGb => format!("Scanning {}", target),
            Language::Zh => format!("正在扫描 {}", target),
            Language::Ru => format!("Сканирование {}", target),
            Language::It => format!("Scansione di {}", target),
            Language::Ja => format!("{} をスキャン中", target),
        }
    }

    pub fn results_of(self, target: &str) -> String {
        match self {
            Language::Es => format!("Resultados de {}", target),
            Language::EnGb => format!("Results for {}", target),
            Language::Zh => format!("{} 的分析结果", target),
            Language::Ru => format!("Результаты для {}", target),
            Language::It => format!("Risultati di {}", target),
            Language::Ja => format!("{} の解析結果", target),
        }
    }

    pub fn tab_programs(self, n: usize) -> String {
        match self {
            Language::Es => format!("Programas y software ({})", n),
            Language::EnGb => format!("Programmes & software ({})", n),
            Language::Zh => format!("程序与软件 ({})", n),
            Language::Ru => format!("Программы и ПО ({})", n),
            Language::It => format!("Programmi e software ({})", n),
            Language::Ja => format!("プログラム・ソフト ({})", n),
        }
    }

    pub fn tab_caches(self, n: usize) -> String {
        match self {
            Language::Es => format!("Cachés conocidas ({})", n),
            Language::EnGb => format!("Known caches ({})", n),
            Language::Zh => format!("已知缓存 ({})", n),
            Language::Ru => format!("Известные кэши ({})", n),
            Language::It => format!("Cache note ({})", n),
            Language::Ja => format!("既知のキャッシュ ({})", n),
        }
    }

    pub fn tab_duplicates(self, n: usize) -> String {
        match self {
            Language::Es => format!("Duplicados y pesados ({})", n),
            Language::EnGb => format!("Duplicates & large files ({})", n),
            Language::Zh => format!("重复与大文件 ({})", n),
            Language::Ru => format!("Дубликаты и крупные ({})", n),
            Language::It => format!("Duplicati e pesanti ({})", n),
            Language::Ja => format!("重複・大容量 ({})", n),
        }
    }

    pub fn showing_programs(self, shown: usize, total: usize) -> String {
        match self {
            Language::Es => format!(
                "Mostrando {} de {} programas · Haz clic en una fila para ver sus carpetas",
                shown, total
            ),
            Language::EnGb => format!(
                "Showing {} of {} programmes · Click a row to view its folders",
                shown, total
            ),
            Language::Zh => format!(
                "显示 {} / {} 个程序 · 点击行可展开其关联文件夹",
                shown, total
            ),
            Language::Ru => format!(
                "Показано {} из {} программ · Нажмите на строку, чтобы открыть папки",
                shown, total
            ),
            Language::It => format!(
                "Visualizzati {} di {} programmi · Fai clic su una riga per vedere le cartelle",
                shown, total
            ),
            Language::Ja => format!(
                "{} / {} 件のプログラムを表示中 · 行をクリックしてフォルダーを確認",
                shown, total
            ),
        }
    }

    pub fn folders_badge(self, n: usize) -> String {
        match self {
            Language::Es => {
                if n == 1 {
                    "1 carpeta".to_string()
                } else {
                    format!("{} carpetas", n)
                }
            }
            Language::EnGb => {
                if n == 1 {
                    "1 folder".to_string()
                } else {
                    format!("{} folders", n)
                }
            }
            Language::Zh => format!("{} 个文件夹", n),
            Language::Ru => format!("Папок: {}", n),
            Language::It => {
                if n == 1 {
                    "1 cartella".to_string()
                } else {
                    format!("{} cartelle", n)
                }
            }
            Language::Ja => format!("{} フォルダー", n),
        }
    }

    pub fn files_count_label(self, count_str: &str) -> String {
        match self {
            Language::Es => format!("{} archivos", count_str),
            Language::EnGb => format!("{} files", count_str),
            Language::Zh => format!("{} 个文件", count_str),
            Language::Ru => format!("Файлов: {}", count_str),
            Language::It => format!("{} file", count_str),
            Language::Ja => format!("{} ファイル", count_str),
        }
    }

    pub fn skipped_dirs_label(self, count_str: &str) -> String {
        match self {
            Language::Es => format!("{} carpetas sin permiso", count_str),
            Language::EnGb => format!("{} restricted folders skipped", count_str),
            Language::Zh => format!("已跳过 {} 个无权限文件夹", count_str),
            Language::Ru => format!("Пропущено папок без доступа: {}", count_str),
            Language::It => format!("{} cartelle senza permessi", count_str),
            Language::Ja => format!("アクセス不可 {} フォルダーをスキップ", count_str),
        }
    }

    pub fn pdfs_kpi_sub(self, size_str: &str, count: usize) -> String {
        match self {
            Language::Es => format!("Solo PDFs: {} ({} archivos)", size_str, count),
            Language::EnGb => format!("PDFs only: {} ({} files)", size_str, count),
            Language::Zh => format!("仅 PDF: {} ({} 个文件)", size_str, count),
            Language::Ru => format!("Только PDF: {} (файлов: {})", size_str, count),
            Language::It => format!("Solo PDF: {} ({} file)", size_str, count),
            Language::Ja => format!("PDF のみ: {} ({} 件)", size_str, count),
        }
    }

    pub fn dup_groups_sub(self, count: usize) -> String {
        match self {
            Language::Es => format!("{} grupos repetidos recuperables", count),
            Language::EnGb => format!("{} reclaimable duplicate groups", count),
            Language::Zh => format!("{} 组可回收重复文件", count),
            Language::Ru => format!("Групп повторов для очистки: {}", count),
            Language::It => format!("{} gruppi ripetuti recuperabili", count),
            Language::Ja => format!("{} 件の整理可能な重複グループ", count),
        }
    }

    pub fn all_pdfs_tab(self, count: usize) -> String {
        match self {
            Language::Es => format!("Todos mis PDFs ({})", count),
            Language::EnGb => format!("All my PDFs ({})", count),
            Language::Zh => format!("所有 PDF ({})", count),
            Language::Ru => format!("Все PDF ({})", count),
            Language::It => format!("Tutti i PDF ({})", count),
            Language::Ja => format!("すべての PDF ({})", count),
        }
    }

    pub fn subtab_exact_dups(self, count: usize) -> String {
        match self {
            Language::Es => format!("Duplicados exactos ({})", count),
            Language::EnGb => format!("Exact duplicates ({})", count),
            Language::Zh => format!("完全重复 ({})", count),
            Language::Ru => format!("Точные дубликаты ({})", count),
            Language::It => format!("Duplicati esatti ({})", count),
            Language::Ja => format!("完全一致の重複 ({})", count),
        }
    }

    pub fn subtab_similar_names(self, count: usize) -> String {
        match self {
            Language::Es => format!("Nombres similares ({})", count),
            Language::EnGb => format!("Similar names ({})", count),
            Language::Zh => format!("相似文件名 ({})", count),
            Language::Ru => format!("Похожие имена ({})", count),
            Language::It => format!("Nomi simili ({})", count),
            Language::Ja => format!("類似ファイル名 ({})", count),
        }
    }

    pub fn subtab_heavy_files(self, count: usize) -> String {
        match self {
            Language::Es => format!("Archivos más pesados ({})", count),
            Language::EnGb => format!("Largest files ({})", count),
            Language::Zh => format!("最大文件 ({})", count),
            Language::Ru => format!("Самые крупные ({})", count),
            Language::It => format!("File più grandi ({})", count),
            Language::Ja => format!("大容量ファイル ({})", count),
        }
    }
}
