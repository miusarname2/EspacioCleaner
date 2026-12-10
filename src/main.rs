mod apps;
mod duplicates;
mod explorer;
mod icons;
mod icons_svg;
mod model;
mod scanner;
mod styles;

use icons_svg::{IconKind, brand_logo, icon as svg_icon};
use iced::font::{self, Font};
use iced::widget::{
    button, column, container, image, progress_bar, row, rule, scrollable, space, text, text_input,
};
use iced::{Alignment, Color, Element, Length, Size, Subscription, Task, Theme, window};
use model::{
    AppEntry, DriveInfo, FileCategory, FileEntryInfo, ProgressSnapshot, ScanControl, ScanResult,
    format_bytes, format_count,
};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const FONT_SEMIBOLD: Font = Font {
    weight: font::Weight::Semibold,
    ..Font::DEFAULT
};

const FONT_BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..Font::DEFAULT
};

const FONT_MONO: Font = Font::MONOSPACE;

#[cfg(windows)]
const DEFAULT_ROOT_STR: &str = "C:\\";
#[cfg(not(windows))]
const DEFAULT_ROOT_STR: &str = "/";

#[cfg(windows)]
const PATH_PLACEHOLDER: &str = "Ej. C:\\";
#[cfg(target_os = "macos")]
const PATH_PLACEHOLDER: &str = "Ej. /Users/tu_usuario";
#[cfg(target_os = "linux")]
const PATH_PLACEHOLDER: &str = "Ej. /home/tu_usuario";
#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
const PATH_PLACEHOLDER: &str = "Ej. /";

#[cfg(windows)]
const REVEAL_LABEL: &str = "Ver en Explorador";
#[cfg(target_os = "macos")]
const REVEAL_LABEL: &str = "Ver en Finder";
#[cfg(not(any(windows, target_os = "macos")))]
const REVEAL_LABEL: &str = "Ver en carpeta";

#[cfg(windows)]
const OPEN_DIR_LABEL: &str = "Abrir en Explorador";
#[cfg(target_os = "macos")]
const OPEN_DIR_LABEL: &str = "Abrir en Finder";
#[cfg(not(any(windows, target_os = "macos")))]
const OPEN_DIR_LABEL: &str = "Abrir carpeta";

pub fn main() -> iced::Result {
    iced::application(State::boot, State::update, State::view)
        .title("EspacioCleaner — Analizador de Espacio en Disco")
        .theme(State::theme)
        .subscription(State::subscription)
        .window(window::Settings {
            size: Size::new(1220.0, 820.0),
            min_size: Some(Size::new(920.0, 640.0)),
            position: window::Position::Centered,
            icon: icons_svg::window_icon_rgba(),
            ..Default::default()
        })
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MainTab {
    Programs,
    FoldersAndTypes,
    DuplicatesAndHeavy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FolderSubTab {
    Browser,
    Categories,
    PdfList,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DupSubTab {
    ExactDuplicates,
    SimilarNames,
    HeavyFiles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HeavyFilter {
    All,
    Pdf,
    Videos,
    Installers,
}

#[derive(Debug, Clone)]
struct BrowseItem {
    name: String,
    path: PathBuf,
    is_dir: bool,
    size: u64,
    file_count: u64,
    ext: String,
}

struct State {
    dark_mode: bool,
    drives: Vec<DriveInfo>,
    selected_root: PathBuf,
    root_input: String,
    scanning: bool,
    scan_started_at: Option<Instant>,
    scan_control: Option<Arc<ScanControl>>,
    progress: ProgressSnapshot,
    result: Option<ScanResult>,
    app_icons: HashMap<usize, image::Handle>,
    expanded_apps: HashSet<usize>,
    active_tab: MainTab,
    folder_subtab: FolderSubTab,
    dup_subtab: DupSubTab,
    heavy_filter: HeavyFilter,
    app_search: String,
    pdf_search: String,
    heavy_search: String,
    current_browse_dir: Option<PathBuf>,
    browse_items: Vec<BrowseItem>,
    status_note: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    ToggleTheme,
    SelectRoot(PathBuf),
    RootInputChanged(String),
    PickCustomFolder,
    CustomFolderPicked(Option<PathBuf>),
    StartScan,
    CancelScan,
    TickProgress,
    ScanCompleted(Option<ScanResult>),
    SwitchTab(MainTab),
    SwitchFolderSubTab(FolderSubTab),
    SwitchDupSubTab(DupSubTab),
    SetHeavyFilter(HeavyFilter),
    ToggleApp(usize),
    AppSearchChanged(String),
    PdfSearchChanged(String),
    HeavySearchChanged(String),
    NavigateBrowse(PathBuf),
    NavigateBrowseUp,
    OpenFolder(PathBuf),
    RevealFile(PathBuf),
    ResetToSetup,
}

impl State {
    fn boot() -> (Self, Task<Message>) {
        let drives = scanner::list_drives();
        let default_root = drives
            .first()
            .map(|d| d.path.clone())
            .unwrap_or_else(|| PathBuf::from(DEFAULT_ROOT_STR));
        let root_input = default_root.to_string_lossy().to_string();

        (
            Self {
                dark_mode: false,
                drives,
                selected_root: default_root,
                root_input,
                scanning: false,
                scan_started_at: None,
                scan_control: None,
                progress: ProgressSnapshot::default(),
                result: None,
                app_icons: HashMap::new(),
                expanded_apps: HashSet::new(),
                active_tab: MainTab::Programs,
                folder_subtab: FolderSubTab::Browser,
                dup_subtab: DupSubTab::ExactDuplicates,
                heavy_filter: HeavyFilter::All,
                app_search: String::new(),
                pdf_search: String::new(),
                heavy_search: String::new(),
                current_browse_dir: None,
                browse_items: Vec::new(),
                status_note: None,
            },
            Task::none(),
        )
    }

    fn theme(&self) -> Theme {
        if self.dark_mode {
            Theme::Dark
        } else {
            Theme::Light
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.scanning {
            iced::time::every(Duration::from_millis(120)).map(|_| Message::TickProgress)
        } else {
            Subscription::none()
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ToggleTheme => {
                self.dark_mode = !self.dark_mode;
                Task::none()
            }
            Message::SelectRoot(path) => {
                self.root_input = path.to_string_lossy().to_string();
                self.selected_root = path;
                Task::none()
            }
            Message::RootInputChanged(val) => {
                self.root_input = val.clone();
                if !val.trim().is_empty() {
                    self.selected_root = PathBuf::from(val.trim());
                }
                Task::none()
            }
            Message::PickCustomFolder => Task::perform(
                async {
                    tokio::task::spawn_blocking(|| rfd::FileDialog::new().pick_folder())
                        .await
                        .ok()
                        .flatten()
                },
                Message::CustomFolderPicked,
            ),
            Message::CustomFolderPicked(Some(path)) => {
                self.root_input = path.to_string_lossy().to_string();
                self.selected_root = path;
                Task::none()
            }
            Message::CustomFolderPicked(None) => Task::none(),
            Message::StartScan => {
                if self.scanning {
                    return Task::none();
                }
                let root = self.selected_root.clone();
                if !root.exists() {
                    self.status_note = Some(format!(
                        "La ruta \"{}\" no existe o no es accesible.",
                        root.display()
                    ));
                    return Task::none();
                }
                let control = Arc::new(ScanControl::new());
                self.scan_control = Some(control.clone());
                self.scanning = true;
                self.scan_started_at = Some(Instant::now());
                self.status_note = None;
                self.progress = ProgressSnapshot {
                    phase: format!("Escaneando {}...", root.display()),
                    ..Default::default()
                };

                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            let raw = scanner::scan_directory(&root, &control)?;
                            if control.is_cancelled() {
                                return None;
                            }
                            Some(apps::build_scan_result(raw, &control))
                        })
                        .await
                        .ok()
                        .flatten()
                    },
                    Message::ScanCompleted,
                )
            }
            Message::CancelScan => {
                if let Some(ctrl) = &self.scan_control {
                    ctrl.cancel();
                }
                self.scanning = false;
                self.scan_started_at = None;
                self.scan_control = None;
                self.status_note = Some("Escaneo cancelado por el usuario.".to_string());
                Task::none()
            }
            Message::TickProgress => {
                if let Some(ctrl) = &self.scan_control {
                    self.progress = ctrl.snapshot();
                }
                Task::none()
            }
            Message::ScanCompleted(maybe_res) => {
                self.scanning = false;
                self.scan_started_at = None;
                self.scan_control = None;
                if let Some(res) = maybe_res {
                    let mut icons = HashMap::new();
                    for app in &res.apps {
                        if let Some(ico) = &app.icon {
                            icons.insert(
                                app.id,
                                image::Handle::from_rgba(ico.width, ico.height, ico.pixels.clone()),
                            );
                        }
                    }
                    self.app_icons = icons;
                    self.expanded_apps.clear();
                    let root = res.root.clone();
                    self.result = Some(res);
                    self.load_browse_dir(&root);
                    self.status_note = None;
                } else {
                    self.status_note =
                        Some("El escaneo no produjo resultados o fue cancelado.".to_string());
                }
                Task::none()
            }
            Message::SwitchTab(tab) => {
                self.active_tab = tab;
                Task::none()
            }
            Message::SwitchFolderSubTab(sub) => {
                self.folder_subtab = sub;
                Task::none()
            }
            Message::SwitchDupSubTab(sub) => {
                self.dup_subtab = sub;
                Task::none()
            }
            Message::SetHeavyFilter(f) => {
                self.heavy_filter = f;
                Task::none()
            }
            Message::ToggleApp(id) => {
                if !self.expanded_apps.remove(&id) {
                    self.expanded_apps.insert(id);
                }
                Task::none()
            }
            Message::AppSearchChanged(s) => {
                self.app_search = s;
                Task::none()
            }
            Message::PdfSearchChanged(s) => {
                self.pdf_search = s;
                Task::none()
            }
            Message::HeavySearchChanged(s) => {
                self.heavy_search = s;
                Task::none()
            }
            Message::NavigateBrowse(dir) => {
                self.load_browse_dir(&dir);
                Task::none()
            }
            Message::NavigateBrowseUp => {
                if let (Some(cur), Some(res)) = (&self.current_browse_dir, &self.result) {
                    if cur != &res.root {
                        if let Some(parent) = cur.parent() {
                            let p = parent.to_path_buf();
                            self.load_browse_dir(&p);
                        }
                    }
                }
                Task::none()
            }
            Message::OpenFolder(path) => {
                explorer::open_folder(&path);
                Task::none()
            }
            Message::RevealFile(path) => {
                explorer::reveal_file(&path);
                Task::none()
            }
            Message::ResetToSetup => {
                self.result = None;
                self.drives = scanner::list_drives();
                Task::none()
            }
        }
    }

    fn load_browse_dir(&mut self, dir: &Path) {
        let Some(res) = &self.result else {
            return;
        };
        let mut items = Vec::new();
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let Ok(ft) = entry.file_type() else {
                    continue;
                };
                if ft.is_symlink() {
                    continue;
                }
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if ft.is_dir() {
                    let (size, file_count) = res
                        .folder_stats
                        .get(&path)
                        .map(|s| (s.bytes, s.file_count))
                        .unwrap_or((0, 0));
                    items.push(BrowseItem {
                        name,
                        path,
                        is_dir: true,
                        size,
                        file_count,
                        ext: String::new(),
                    });
                } else if ft.is_file() {
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    let ext = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    items.push(BrowseItem {
                        name,
                        path,
                        is_dir: false,
                        size,
                        file_count: 1,
                        ext,
                    });
                }
            }
        }
        items.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
        self.current_browse_dir = Some(dir.to_path_buf());
        self.browse_items = items;
    }

    fn selected_drive_match(&self) -> Option<&DriveInfo> {
        let sel = self.selected_root.to_string_lossy().to_ascii_lowercase();
        self.drives
            .iter()
            .find(|d| d.path.to_string_lossy().to_ascii_lowercase() == sel)
    }

    fn selected_target_label(&self) -> String {
        if let Some(d) = self.selected_drive_match() {
            d.display_name()
        } else {
            self.selected_root
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| format!("Carpeta ({})", n))
                .unwrap_or_else(|| "Carpeta personalizada".to_string())
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let theme = self.theme();
        let c = styles::colors(&theme);

        let top_bar = self.view_header(c);
        let top_rule = rule::horizontal(1).style(styles::hairline_rule);

        let body: Element<'_, Message> = if self.scanning {
            self.view_scanning(c)
        } else if let Some(res) = &self.result {
            self.view_results(res, c)
        } else {
            self.view_setup(c)
        };

        container(column![top_bar, top_rule, body].spacing(0))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(styles::app_shell_bg)
            .into()
    }

    fn view_header(&self, c: styles::PaletteColors) -> Element<'_, Message> {
        let brand = row![
            brand_logo(self.dark_mode, 32.0),
            row![
                text("EspacioCleaner")
                    .size(18)
                    .font(FONT_SEMIBOLD)
                    .color(c.on_surface),
                text("Limpieza 100% manual y segura")
                    .size(13)
                    .color(c.on_surface_variant),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        let read_only_badge = container(
            row![
                svg_icon(IconKind::ShieldCheck, 14.0, c.on_secondary_container),
                text("Solo lectura")
                    .size(12)
                    .font(FONT_SEMIBOLD)
                    .color(c.on_secondary_container),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([5, 10])
        .style(move |_| styles::badge_box(c.secondary_container, c.on_secondary_container, None));

        let (theme_icon, theme_label) = if self.dark_mode {
            (IconKind::Sun, "Modo claro")
        } else {
            (IconKind::Moon, "Modo oscuro")
        };

        let theme_btn = button(
            row![
                svg_icon(theme_icon, 16.0, c.on_surface),
                text(theme_label).size(12).font(FONT_SEMIBOLD),
            ]
            .spacing(7)
            .align_y(Alignment::Center),
        )
        .padding([7, 12])
        .style(styles::secondary_button)
        .on_press(Message::ToggleTheme);

        let right_controls = row![read_only_badge, theme_btn]
            .spacing(12)
            .align_y(Alignment::Center);

        container(
            row![brand, space::horizontal(), right_controls]
                .align_y(Alignment::Center)
                .width(Length::Fill),
        )
        .padding([12, 24])
        .width(Length::Fill)
        .style(styles::header_bar)
        .into()
    }

    fn view_setup(&self, c: styles::PaletteColors) -> Element<'_, Message> {
        let page_heading = column![
            text("¿Qué unidad o carpeta quieres analizar?")
                .size(24)
                .font(FONT_BOLD)
                .color(c.on_surface),
            text("Visualiza qué programas, carpetas y archivos ocupan tu espacio. El escaneo es de solo lectura y nunca elimina nada sin tu confirmación.")
                .size(14)
                .color(c.on_surface_variant),
        ]
        .spacing(6);

        let drives_header = row![
            text("Unidades locales detectadas")
                .size(15)
                .font(FONT_SEMIBOLD)
                .color(c.on_surface),
            space::horizontal(),
            text(format!("{} discos disponibles", self.drives.len()))
                .size(12)
                .font(FONT_MONO)
                .color(c.on_surface_variant),
        ]
        .align_y(Alignment::Center);

        let mut drive_grid = column![].spacing(12);
        for pair in self.drives.chunks(2) {
            let mut r = row![].spacing(12);
            for d in pair {
                let is_selected = self
                    .selected_root
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&d.path.to_string_lossy());
                let used = d.used_bytes();
                let ratio = if d.total_bytes > 0 {
                    (used as f32 / d.total_bytes as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let pct = ratio * 100.0;
                let bar_color = if pct >= 85.0 {
                    c.error
                } else if pct >= 65.0 {
                    c.tertiary
                } else {
                    c.secondary
                };
                let icon_color = if is_selected {
                    c.primary
                } else {
                    c.on_surface_variant
                };

                let card = button(
                    column![
                        row![
                            row![
                                svg_icon(IconKind::HardDrive, 18.0, icon_color),
                                text(d.display_name())
                                    .size(15)
                                    .font(FONT_SEMIBOLD)
                                    .color(c.on_surface),
                            ]
                            .spacing(8)
                            .align_y(Alignment::Center),
                            space::horizontal(),
                            text(format!("{:.0}%", pct))
                                .size(12)
                                .font(FONT_MONO)
                                .color(bar_color),
                        ]
                        .align_y(Alignment::Center),
                        progress_bar(0.0..=1.0, ratio)
                            .girth(6)
                            .style(move |t| styles::bar_style(t, bar_color)),
                        row![
                            text(format!(
                                "{} / {}",
                                format_bytes(used),
                                format_bytes(d.total_bytes)
                            ))
                            .size(12)
                            .font(FONT_MONO)
                            .color(c.on_surface_variant),
                            space::horizontal(),
                            text(format!("{} libres", format_bytes(d.free_bytes)))
                                .size(12)
                                .font(FONT_MONO)
                                .color(c.on_surface_variant),
                        ]
                        .align_y(Alignment::Center),
                    ]
                    .spacing(12),
                )
                .width(Length::Fill)
                .padding(16)
                .style(move |t, s| styles::drive_card(t, s, is_selected))
                .on_press(Message::SelectRoot(d.path.clone()));

                r = r.push(card);
            }
            if pair.len() == 1 {
                r = r.push(space::horizontal().width(Length::Fill));
            }
            drive_grid = drive_grid.push(r);
        }

        let custom_folder_card = container(
            row![
                column![
                    text("Ruta seleccionada para analizar")
                        .size(12)
                        .font(FONT_SEMIBOLD)
                        .color(c.on_surface_variant),
                    text_input(PATH_PLACEHOLDER, &self.root_input)
                        .on_input(Message::RootInputChanged)
                        .font(FONT_MONO)
                        .size(13)
                        .padding([9, 12])
                        .style(styles::clean_input_style),
                ]
                .spacing(6)
                .width(Length::Fill),
                button(
                    row![
                        svg_icon(IconKind::FolderOpen, 17.0, c.on_surface),
                        text("Elegir otra carpeta")
                            .size(13)
                            .font(FONT_SEMIBOLD),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .padding([10, 16])
                .style(styles::secondary_button)
                .on_press(Message::PickCustomFolder),
            ]
            .spacing(16)
            .align_y(Alignment::End),
        )
        .padding(16)
        .width(Length::Fill)
        .style(styles::panel_lowest);

        let mut left_col = column![
            column![drives_header, drive_grid].spacing(10),
            custom_folder_card,
        ]
        .spacing(20)
        .width(Length::FillPortion(8));

        if let Some(note) = &self.status_note {
            left_col = left_col.push(
                container(text(note).size(13).color(c.on_error_container))
                    .padding([10, 14])
                    .width(Length::Fill)
                    .style(move |_| styles::badge_box(c.error_container, c.on_error_container, None)),
            );
        }

        // Right Column: Summary Aside
        let aside_card = container(
            column![
                column![
                    text("Destino del análisis")
                        .size(12)
                        .font(FONT_SEMIBOLD)
                        .color(c.on_surface_variant),
                    text(self.selected_target_label())
                        .size(18)
                        .font(FONT_SEMIBOLD)
                        .color(c.on_surface),
                    text(self.selected_root.to_string_lossy().to_string())
                        .size(12)
                        .font(FONT_MONO)
                        .color(c.primary),
                ]
                .spacing(4),
                rule::horizontal(1).style(styles::hairline_rule),
                column![
                    aside_feature_row(
                        IconKind::ShieldCheck,
                        c.secondary,
                        "Modo solo lectura",
                        "No borra ni mueve archivos automáticamente.",
                        c,
                    ),
                    aside_feature_row(
                        IconKind::Apps,
                        c.tertiary,
                        "Programas y cachés",
                        "Identifica carpetas reales de cada software.",
                        c,
                    ),
                    aside_feature_row(
                        IconKind::Copy,
                        c.primary,
                        "Duplicados y PDFs",
                        "Agrupa copias exactas y documentos pesados.",
                        c,
                    ),
                ]
                .spacing(14),
                button(
                    row![
                        svg_icon(IconKind::Radar, 18.0, c.on_primary),
                        text("Iniciar escaneo rápido")
                            .size(14)
                            .font(FONT_SEMIBOLD),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([12, 16])
                .style(styles::primary_button)
                .on_press(Message::StartScan),
            ]
            .spacing(18),
        )
        .padding(20)
        .width(Length::FillPortion(4))
        .style(styles::panel_low);

        let workspace_grid = row![left_col, aside_card]
            .spacing(24)
            .align_y(Alignment::Start);

        scrollable(
            container(
                container(column![page_heading, workspace_grid].spacing(28))
                    .max_width(1160)
                    .width(Length::Fill)
                    .padding([32, 24]),
            )
            .width(Length::Fill)
            .center_x(Length::Fill),
        )
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
    }

    fn view_scanning(&self, c: styles::PaletteColors) -> Element<'_, Message> {
        let p = &self.progress;
        let elapsed_secs = self
            .scan_started_at
            .map(|t| t.elapsed().as_secs())
            .unwrap_or(0);
        let mins = elapsed_secs / 60;
        let secs = elapsed_secs % 60;

        let estimated_ratio = if p.phase.contains("duplicados") {
            0.96
        } else if p.phase.contains("Clasificando") {
            0.92
        } else if let Some(d) = self.selected_drive_match() {
            let used = d.used_bytes().max(1);
            (p.bytes as f32 / used as f32).clamp(0.03, 0.89)
        } else {
            let pulse = ((elapsed_secs % 10) as f32 + 1.0) / 12.0;
            pulse.clamp(0.12, 0.88)
        };

        let pct_label = format!("{:.0}%", estimated_ratio * 100.0);

        let current_display = if p.current_path.is_empty() {
            "Preparando lectura paralela...".to_string()
        } else {
            p.current_path.clone()
        };

        let header = column![
            row![
                container(space::horizontal())
                    .width(8)
                    .height(8)
                    .style(move |_| styles::dot_badge(c.secondary)),
                text(format!("Escaneando {}", self.selected_target_label()))
                    .size(12)
                    .font(FONT_MONO)
                    .color(c.on_surface_variant),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            text(&p.phase)
                .size(24)
                .font(FONT_BOLD)
                .color(c.on_surface),
            text("Leyendo archivos en paralelo sin privilegios de administrador. Las carpetas protegidas del sistema se omiten automáticamente.")
                .size(14)
                .color(c.on_surface_variant),
        ]
        .spacing(8);

        let progress_section = column![
            row![
                text("Progreso del análisis")
                    .size(12)
                    .font(FONT_SEMIBOLD)
                    .color(c.on_surface_variant),
                space::horizontal(),
                text(pct_label)
                    .size(13)
                    .font(FONT_MONO)
                    .color(c.primary),
            ]
            .align_y(Alignment::Center),
            progress_bar(0.0..=1.0, estimated_ratio)
                .girth(8)
                .style(move |t| styles::bar_style(t, c.primary)),
        ]
        .spacing(8);

        let metrics_row = row![
            metric_card("Archivos leídos", format_count(p.files), c.on_surface, c),
            metric_card("Carpetas revisadas", format_count(p.dirs), c.on_surface, c),
            metric_card("Tamaño acumulado", format_bytes(p.bytes), c.primary, c),
        ]
        .spacing(16);

        let path_box = container(
            column![
                text("Ruta inspeccionada actualmente")
                    .size(12)
                    .font(FONT_SEMIBOLD)
                    .color(c.on_surface_variant),
                text(truncate_middle(&current_display, 96))
                    .size(13)
                    .font(FONT_MONO)
                    .color(c.on_surface),
            ]
            .spacing(4),
        )
        .padding(14)
        .width(Length::Fill)
        .style(styles::path_inspector_box);

        let footer = row![
            text(format!("Tiempo transcurrido: {:02}:{:02}", mins, secs))
                .size(12)
                .font(FONT_MONO)
                .color(c.on_surface_variant),
            space::horizontal(),
            button(
                row![
                    svg_icon(IconKind::Close, 16.0, c.on_surface),
                    text("Cancelar escaneo").size(13).font(FONT_SEMIBOLD),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding([9, 16])
            .style(styles::secondary_button)
            .on_press(Message::CancelScan),
        ]
        .align_y(Alignment::Center);

        let main_panel = container(
            column![
                progress_section,
                metrics_row,
                path_box,
                rule::horizontal(1).style(styles::hairline_rule),
                footer,
            ]
            .spacing(22),
        )
        .padding(24)
        .width(Length::Fill)
        .style(styles::panel_low);

        container(
            container(column![header, main_panel].spacing(24))
                .max_width(960)
                .width(Length::Fill)
                .padding([40, 24]),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .into()
    }

    fn view_results<'a>(
        &'a self,
        res: &'a ScanResult,
        c: styles::PaletteColors,
    ) -> Element<'a, Message> {
        let pdf_bytes: u64 = res
            .categories
            .iter()
            .find(|(cat, _)| *cat == FileCategory::Pdf)
            .map(|(_, st)| st.bytes)
            .unwrap_or(0);
        let doc_bytes: u64 = res
            .categories
            .iter()
            .find(|(cat, _)| *cat == FileCategory::Documents)
            .map(|(_, st)| st.bytes)
            .unwrap_or(0);
        let wasted_dup: u64 = res.duplicates.iter().map(|d| d.wasted_bytes).sum();

        let target_title = if let Some(d) = self.drives.iter().find(|d| {
            d.path
                .to_string_lossy()
                .eq_ignore_ascii_case(&res.root.to_string_lossy())
        }) {
            d.display_name()
        } else {
            res.root.to_string_lossy().to_string()
        };

        let results_header = row![
            column![
                text(format!("Resultados de {}", target_title))
                    .size(24)
                    .font(FONT_BOLD)
                    .color(c.on_surface),
                text(format!(
                    "{} · {} archivos · {} carpetas · completado en {:.1}s",
                    res.root.display(),
                    format_count(res.total_files),
                    format_count(res.total_dirs),
                    res.duration_secs
                ))
                .size(12)
                .font(FONT_MONO)
                .color(c.on_surface_variant),
            ]
            .spacing(4),
            space::horizontal(),
            row![
                button(text("Nuevo escaneo").size(13).font(FONT_SEMIBOLD))
                    .padding([9, 16])
                    .style(styles::secondary_button)
                    .on_press(Message::ResetToSetup),
                button(
                    row![
                        svg_icon(IconKind::Refresh, 16.0, c.on_primary),
                        text("Reescanear ahora").size(13).font(FONT_SEMIBOLD),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .padding([9, 16])
                .style(styles::primary_button)
                .on_press(Message::StartScan),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .align_y(Alignment::Center);

        let kpi_strip = row![
            kpi_card(
                "Espacio analizado",
                format_bytes(res.total_bytes),
                format!("{} carpetas sin permiso", format_count(res.skipped_dirs)),
                IconKind::HardDrive,
                c.tertiary,
                c.on_surface,
                c,
            ),
            kpi_card(
                "Programas detectados",
                format!("{} apps", res.apps.len()),
                "Ordenados de mayor a menor peso".to_string(),
                IconKind::Apps,
                c.primary,
                c.on_surface,
                c,
            ),
            kpi_card(
                "PDFs y documentos",
                format_bytes(pdf_bytes + doc_bytes),
                format!(
                    "Solo PDFs: {} ({} archivos)",
                    format_bytes(pdf_bytes),
                    res.pdf_files.len()
                ),
                IconKind::Document,
                c.secondary,
                c.on_surface,
                c,
            ),
            kpi_card(
                "Duplicados exactos",
                format_bytes(wasted_dup),
                format!("{} grupos repetidos recuperables", res.duplicates.len()),
                IconKind::Copy,
                c.error,
                c.error,
                c,
            ),
        ]
        .spacing(14);

        let tabs_bar = column![
            row![
                underline_tab(
                    format!("Programas y software ({})", res.apps.len()),
                    self.active_tab == MainTab::Programs,
                    Message::SwitchTab(MainTab::Programs),
                    c,
                ),
                underline_tab(
                    "Carpetas y tipos",
                    self.active_tab == MainTab::FoldersAndTypes,
                    Message::SwitchTab(MainTab::FoldersAndTypes),
                    c,
                ),
                underline_tab(
                    format!(
                        "Duplicados y pesados ({})",
                        res.duplicates.len() + res.similar_files.len()
                    ),
                    self.active_tab == MainTab::DuplicatesAndHeavy,
                    Message::SwitchTab(MainTab::DuplicatesAndHeavy),
                    c,
                ),
            ]
            .spacing(24),
            rule::horizontal(1).style(styles::hairline_rule),
        ]
        .spacing(0);

        let tab_body = match self.active_tab {
            MainTab::Programs => self.view_programs_tab(res, c),
            MainTab::FoldersAndTypes => self.view_folders_tab(res, c),
            MainTab::DuplicatesAndHeavy => self.view_duplicates_tab(res, c),
        };

        container(
            container(
                column![results_header, kpi_strip, tabs_bar, tab_body]
                    .spacing(20)
                    .height(Length::Fill),
            )
            .max_width(1200)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding([24, 24]),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .into()
    }

    fn view_programs_tab<'a>(
        &'a self,
        res: &'a ScanResult,
        c: styles::PaletteColors,
    ) -> Element<'a, Message> {
        let query = self.app_search.trim().to_ascii_lowercase();
        let filtered: Vec<&AppEntry> = res
            .apps
            .iter()
            .filter(|a| {
                if query.is_empty() {
                    true
                } else {
                    a.name.to_ascii_lowercase().contains(&query)
                        || a.publisher.to_ascii_lowercase().contains(&query)
                        || a.folders
                            .iter()
                            .any(|f| f.path.to_string_lossy().to_ascii_lowercase().contains(&query))
                }
            })
            .collect();

        let search_input = container(
            row![
                svg_icon(IconKind::Search, 16.0, c.on_surface_variant),
                text_input(
                    "Buscar programa o carpeta (ej. Chrome, Docker, npm...)",
                    &self.app_search
                )
                .on_input(Message::AppSearchChanged)
                .size(14)
                .padding([8, 4])
                .style(|t, _s| {
                    let c = styles::colors(t);
                    text_input::Style {
                        background: iced::Background::Color(Color::TRANSPARENT),
                        border: iced::Border::default(),
                        icon: c.on_surface_variant,
                        placeholder: c.on_surface_variant,
                        value: c.on_surface,
                        selection: c.primary_container,
                    }
                }),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([2, 12])
        .width(Length::FillPortion(4))
        .style(styles::panel_lowest);

        let search_bar = row![
            search_input,
            space::horizontal(),
            text(format!(
                "Mostrando {} de {} programas · Haz clic en una fila para ver sus carpetas",
                filtered.len(),
                res.apps.len()
            ))
            .size(13)
            .color(c.on_surface_variant),
        ]
        .spacing(16)
        .align_y(Alignment::Center);

        let table_header = container(
            row![
                text("Programa / Origen")
                    .size(12)
                    .font(FONT_SEMIBOLD)
                    .color(c.on_surface_variant)
                    .width(Length::FillPortion(5)),
                text("Proporción del disco")
                    .size(12)
                    .font(FONT_SEMIBOLD)
                    .color(c.on_surface_variant)
                    .width(Length::FillPortion(4)),
                text("Tamaño")
                    .size(12)
                    .font(FONT_SEMIBOLD)
                    .color(c.on_surface_variant)
                    .align_x(Alignment::End)
                    .width(Length::FillPortion(2)),
                text("Carpetas")
                    .size(12)
                    .font(FONT_SEMIBOLD)
                    .color(c.on_surface_variant)
                    .align_x(Alignment::End)
                    .width(Length::FillPortion(2)),
            ]
            .spacing(16)
            .align_y(Alignment::Center),
        )
        .padding([10, 16])
        .width(Length::Fill)
        .style(styles::table_header_bar);

        let max_app_bytes = res.apps.first().map(|a| a.total_bytes).unwrap_or(1).max(1);
        let mut rows_col = column![].spacing(0).width(Length::Fill);

        if filtered.is_empty() {
            rows_col = rows_col.push(
                container(
                    text("No se encontraron programas que coincidan con tu búsqueda.")
                        .size(14)
                        .color(c.on_surface_variant),
                )
                .padding(24),
            );
        }

        for (idx, app) in filtered.iter().enumerate() {
            if idx > 0 {
                rows_col = rows_col.push(rule::horizontal(1).style(styles::hairline_rule));
            }
            let expanded = self.expanded_apps.contains(&app.id);
            let ratio_max = (app.total_bytes as f32 / max_app_bytes as f32).clamp(0.02, 1.0);
            let pct_total = if res.total_bytes > 0 {
                (app.total_bytes as f64 / res.total_bytes as f64) * 100.0
            } else {
                0.0
            };

            let icon_widget: Element<'a, Message> = if let Some(handle) = self.app_icons.get(&app.id) {
                image(handle.clone()).width(36).height(36).into()
            } else {
                fallback_app_badge(app, c)
            };

            let subtitle = match (app.publisher.is_empty(), app.version.is_empty()) {
                (false, false) => format!("{} · v{}", app.publisher, app.version),
                (false, true) => app.publisher.clone(),
                (true, false) => format!("v{}", app.version),
                (true, true) => {
                    if app.from_registry {
                        "Aplicación instalada".to_string()
                    } else {
                        "Detectado en disco".to_string()
                    }
                }
            };

            let bar_color = if pct_total >= 6.0 {
                c.primary
            } else if pct_total >= 2.5 {
                c.tertiary
            } else {
                c.secondary
            };

            let folders_count_text = if app.folders.len() == 1 {
                "1 carpeta".to_string()
            } else {
                format!("{} carpetas", app.folders.len())
            };

            let chevron = if expanded {
                IconKind::ChevronUp
            } else {
                IconKind::ChevronDown
            };

            let row_btn = button(
                row![
                    row![
                        icon_widget,
                        column![
                            text(&app.name)
                                .size(15)
                                .font(FONT_SEMIBOLD)
                                .color(c.on_surface),
                            text(subtitle)
                                .size(13)
                                .color(c.on_surface_variant),
                        ]
                        .spacing(2),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center)
                    .width(Length::FillPortion(5)),
                    row![
                        progress_bar(0.0..=1.0, ratio_max)
                            .girth(6)
                            .style(move |t| styles::bar_style(t, bar_color))
                            .length(Length::Fill),
                        text(format!("{:.1}%", pct_total))
                            .size(12)
                            .font(FONT_MONO)
                            .color(c.on_surface_variant)
                            .align_x(Alignment::End)
                            .width(48),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center)
                    .width(Length::FillPortion(4)),
                    text(format_bytes(app.total_bytes))
                        .size(13)
                        .font(FONT_MONO)
                        .color(c.on_surface)
                        .align_x(Alignment::End)
                        .width(Length::FillPortion(2)),
                    row![
                        space::horizontal(),
                        container(
                            text(folders_count_text)
                                .size(12)
                                .font(FONT_MONO)
                                .color(c.on_surface_variant),
                        )
                        .padding([3, 8])
                        .style(move |_| styles::badge_box(
                            c.surface_container,
                            c.on_surface_variant,
                            Some(c.outline_variant),
                        )),
                        svg_icon(chevron, 16.0, c.on_surface_variant),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .width(Length::FillPortion(2)),
                ]
                .spacing(16)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([13, 16])
            .style(styles::row_toggle_button)
            .on_press(Message::ToggleApp(app.id));

            rows_col = rows_col.push(row_btn);

            if expanded {
                let mut folder_rows = column![].spacing(8);
                for f in &app.folders {
                    let folder_path = f.path.clone();
                    folder_rows = folder_rows.push(
                        row![
                            column![
                                text(&f.label)
                                    .size(12)
                                    .font(FONT_SEMIBOLD)
                                    .color(c.on_surface_variant),
                                text(f.path.to_string_lossy().to_string())
                                    .size(12)
                                    .font(FONT_MONO)
                                    .color(c.on_surface),
                            ]
                            .spacing(2)
                            .width(Length::Fill),
                            row![
                                text(format!(
                                    "{} · {} archivos",
                                    format_bytes(f.bytes),
                                    format_count(f.file_count)
                                ))
                                .size(12)
                                .font(FONT_MONO)
                                .color(c.on_surface_variant),
                                button(
                                    row![
                                        svg_icon(IconKind::FolderOpen, 14.0, c.primary),
                                        text("Abrir carpeta")
                                            .size(12)
                                            .font(FONT_SEMIBOLD),
                                    ]
                                    .spacing(6)
                                    .align_y(Alignment::Center),
                                )
                                .padding([5, 10])
                                .style(styles::link_action_button)
                                .on_press(Message::OpenFolder(folder_path)),
                            ]
                            .spacing(14)
                            .align_y(Alignment::Center),
                        ]
                        .spacing(12)
                        .align_y(Alignment::Center),
                    );
                }

                let details_panel = container(
                    row![
                        space::horizontal().width(48),
                        folder_rows.width(Length::Fill),
                    ]
                )
                .padding([12, 16])
                .width(Length::Fill)
                .style(move |t| container::Style {
                    background: Some(iced::Background::Color(styles::colors(t).surface_low)),
                    ..Default::default()
                });

                rows_col = rows_col
                    .push(rule::horizontal(1).style(styles::hairline_rule))
                    .push(details_panel);
            }
        }

        let table_card = container(
            column![
                table_header,
                rule::horizontal(1).style(styles::hairline_rule),
                scrollable(rows_col).height(Length::Fill).width(Length::Fill),
            ]
            .spacing(0)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(styles::panel_lowest);

        column![search_bar, table_card]
            .spacing(14)
            .height(Length::Fill)
            .into()
    }

    fn view_folders_tab<'a>(
        &'a self,
        res: &'a ScanResult,
        c: styles::PaletteColors,
    ) -> Element<'a, Message> {
        let sub_nav = row![
            subtab_btn(
                "Explorar carpetas",
                self.folder_subtab == FolderSubTab::Browser,
                Message::SwitchFolderSubTab(FolderSubTab::Browser),
            ),
            subtab_btn(
                "Distribución por tipo de archivo",
                self.folder_subtab == FolderSubTab::Categories,
                Message::SwitchFolderSubTab(FolderSubTab::Categories),
            ),
            subtab_btn(
                format!("Todos mis PDFs ({})", res.pdf_files.len()),
                self.folder_subtab == FolderSubTab::PdfList,
                Message::SwitchFolderSubTab(FolderSubTab::PdfList),
            ),
        ]
        .spacing(8);

        let body: Element<'a, Message> = match self.folder_subtab {
            FolderSubTab::Browser => self.view_folder_browser(res, c),
            FolderSubTab::Categories => self.view_categories_summary(res, c),
            FolderSubTab::PdfList => self.view_pdf_list(res, c),
        };

        column![sub_nav, body].spacing(14).height(Length::Fill).into()
    }

    fn view_folder_browser<'a>(
        &'a self,
        res: &'a ScanResult,
        c: styles::PaletteColors,
    ) -> Element<'a, Message> {
        let mut shortcuts_row = row![].spacing(8);
        for sc in res.user_shortcuts.iter().take(7) {
            let active = self.current_browse_dir.as_ref() == Some(&sc.path);
            let p = sc.path.clone();
            shortcuts_row = shortcuts_row.push(
                button(
                    column![
                        text(&sc.label).size(12).font(FONT_SEMIBOLD),
                        text(format!(
                            "{} · {} arch.",
                            format_bytes(sc.bytes),
                            format_count(sc.file_count)
                        ))
                        .size(11)
                        .font(FONT_MONO),
                    ]
                    .spacing(2),
                )
                .padding([7, 12])
                .style(move |t, s| styles::subtab_button(t, s, active))
                .on_press(Message::NavigateBrowse(p)),
            );
        }

        let cur_dir = self
            .current_browse_dir
            .clone()
            .unwrap_or_else(|| res.root.clone());
        let can_go_up = cur_dir != res.root;

        let mut nav_bar = row![].spacing(10).align_y(Alignment::Center);
        if can_go_up {
            nav_bar = nav_bar.push(
                button(
                    row![
                        svg_icon(IconKind::ArrowUp, 15.0, c.on_surface),
                        text("Subir nivel").size(12).font(FONT_SEMIBOLD),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([8, 12])
                .style(styles::secondary_button)
                .on_press(Message::NavigateBrowseUp),
            );
        }
        nav_bar = nav_bar.push(
            container(
                text(cur_dir.to_string_lossy().to_string())
                    .size(13)
                    .font(FONT_MONO)
                    .color(c.on_surface),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .style(styles::path_inspector_box),
        );
        nav_bar = nav_bar.push(
            button(
                row![
                    svg_icon(IconKind::FolderOpen, 15.0, c.on_surface),
                    text(OPEN_DIR_LABEL).size(12).font(FONT_SEMIBOLD),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([8, 12])
            .style(styles::secondary_button)
            .on_press(Message::OpenFolder(cur_dir.clone())),
        );

        let parent_size = res
            .folder_stats
            .get(&cur_dir)
            .map(|s| s.bytes)
            .unwrap_or(res.total_bytes)
            .max(1);

        let mut list = column![].spacing(0).width(Length::Fill);
        for (idx, item) in self.browse_items.iter().take(300).enumerate() {
            if idx > 0 {
                list = list.push(rule::horizontal(1).style(styles::hairline_rule));
            }
            let ratio = (item.size as f32 / parent_size as f32).clamp(0.0, 1.0);
            if item.is_dir {
                let p_nav = item.path.clone();
                let p_open = item.path.clone();
                list = list.push(
                    container(
                        row![
                            button(
                                row![
                                    container(svg_icon(IconKind::Folder, 16.0, c.primary))
                                        .width(30)
                                        .height(30)
                                        .center_x(30)
                                        .center_y(30)
                                        .style(move |_| styles::badge_box(
                                            c.primary_container,
                                            c.primary,
                                            None
                                        )),
                                    column![
                                        text(&item.name)
                                            .size(14)
                                            .font(FONT_SEMIBOLD)
                                            .color(c.on_surface),
                                        text(format!(
                                            "{} archivos",
                                            format_count(item.file_count)
                                        ))
                                        .size(11)
                                        .font(FONT_MONO)
                                        .color(c.on_surface_variant),
                                    ]
                                    .spacing(2)
                                    .width(Length::Fill),
                                    svg_icon(IconKind::ChevronRight, 15.0, c.on_surface_variant),
                                ]
                                .spacing(10)
                                .align_y(Alignment::Center),
                            )
                            .width(Length::FillPortion(5))
                            .padding([6, 8])
                            .style(styles::row_toggle_button)
                            .on_press(Message::NavigateBrowse(p_nav)),
                            row![
                                progress_bar(0.0..=1.0, ratio)
                                    .girth(6)
                                    .style(move |t| styles::bar_style(t, c.tertiary))
                                    .length(Length::Fill),
                                text(format_bytes(item.size))
                                    .size(12)
                                    .font(FONT_MONO)
                                    .color(c.on_surface)
                                    .align_x(Alignment::End)
                                    .width(78),
                            ]
                            .spacing(10)
                            .align_y(Alignment::Center)
                            .width(Length::FillPortion(3)),
                            button(
                                row![
                                    svg_icon(IconKind::FolderOpen, 14.0, c.primary),
                                    text("Abrir").size(12).font(FONT_SEMIBOLD),
                                ]
                                .spacing(5)
                                .align_y(Alignment::Center),
                            )
                            .padding([6, 10])
                            .style(styles::link_action_button)
                            .on_press(Message::OpenFolder(p_open)),
                        ]
                        .spacing(12)
                        .align_y(Alignment::Center),
                    )
                    .padding([8, 14])
                    .width(Length::Fill),
                );
            } else {
                let p_rev = item.path.clone();
                let cat = FileCategory::from_extension(&item.ext);
                let (cat_icon, tint) = category_visuals(cat, c);
                let ext_label = if item.ext.is_empty() {
                    "ARCHIVO".to_string()
                } else {
                    item.ext.to_ascii_uppercase()
                };
                list = list.push(
                    container(
                        row![
                            row![
                                container(svg_icon(cat_icon, 16.0, tint))
                                    .width(30)
                                    .height(30)
                                    .center_x(30)
                                    .center_y(30)
                                    .style(move |_| styles::badge_box(
                                        c.surface_container,
                                        tint,
                                        Some(c.outline_variant)
                                    )),
                                text(&item.name)
                                    .size(13)
                                    .color(c.on_surface)
                                    .width(Length::Fill),
                            ]
                            .spacing(10)
                            .align_y(Alignment::Center)
                            .width(Length::FillPortion(5)),
                            row![
                                container(
                                    text(ext_label)
                                        .size(11)
                                        .font(FONT_MONO)
                                        .color(c.on_surface_variant)
                                )
                                .padding([2, 6])
                                .style(move |_| styles::badge_box(
                                    c.surface_container,
                                    c.on_surface_variant,
                                    Some(c.outline_variant)
                                )),
                                space::horizontal(),
                                text(format_bytes(item.size))
                                    .size(12)
                                    .font(FONT_MONO)
                                    .color(c.on_surface),
                            ]
                            .align_y(Alignment::Center)
                            .width(Length::FillPortion(3)),
                            button(
                                row![
                                    svg_icon(IconKind::FolderOpen, 14.0, c.primary),
                                    text(REVEAL_LABEL).size(12).font(FONT_SEMIBOLD),
                                ]
                                .spacing(5)
                                .align_y(Alignment::Center),
                            )
                            .padding([6, 10])
                            .style(styles::link_action_button)
                            .on_press(Message::RevealFile(p_rev)),
                        ]
                        .spacing(12)
                        .align_y(Alignment::Center),
                    )
                    .padding([9, 14])
                    .width(Length::Fill),
                );
            }
        }

        let table_card = container(
            scrollable(list).height(Length::Fill).width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(styles::panel_lowest);

        column![
            scrollable(shortcuts_row)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::default()
                ))
                .width(Length::Fill),
            nav_bar,
            table_card,
        ]
        .spacing(12)
        .height(Length::Fill)
        .into()
    }

    fn view_categories_summary<'a>(
        &'a self,
        res: &'a ScanResult,
        c: styles::PaletteColors,
    ) -> Element<'a, Message> {
        let total = res.total_bytes.max(1);
        let mut col = column![].spacing(0).width(Length::Fill);

        for (idx, (cat, stats)) in res.categories.iter().enumerate() {
            if idx > 0 {
                col = col.push(rule::horizontal(1).style(styles::hairline_rule));
            }
            let ratio = (stats.bytes as f32 / total as f32).clamp(0.0, 1.0);
            let (cat_icon, tint) = category_visuals(*cat, c);

            let mut row_content = row![
                row![
                    container(svg_icon(cat_icon, 18.0, tint))
                        .width(34)
                        .height(34)
                        .center_x(34)
                        .center_y(34)
                        .style(move |_| styles::badge_box(
                            c.surface_container,
                            tint,
                            Some(c.outline_variant),
                        )),
                    column![
                        text(cat.label())
                            .size(14)
                            .font(FONT_SEMIBOLD)
                            .color(c.on_surface),
                        text(format!("{} archivos", format_count(stats.count)))
                            .size(12)
                            .font(FONT_MONO)
                            .color(c.on_surface_variant),
                    ]
                    .spacing(2),
                ]
                .spacing(12)
                .align_y(Alignment::Center)
                .width(Length::FillPortion(5)),
                row![
                    progress_bar(0.0..=1.0, ratio)
                        .girth(6)
                        .style(move |t| styles::bar_style(t, tint))
                        .length(Length::Fill),
                    text(format!("{:.1}%", ratio * 100.0))
                        .size(12)
                        .font(FONT_MONO)
                        .color(c.on_surface_variant)
                        .align_x(Alignment::End)
                        .width(50),
                ]
                .spacing(12)
                .align_y(Alignment::Center)
                .width(Length::FillPortion(4)),
                text(format_bytes(stats.bytes))
                    .size(13)
                    .font(FONT_MONO)
                    .color(c.on_surface)
                    .align_x(Alignment::End)
                    .width(Length::FillPortion(2)),
            ]
            .spacing(16)
            .align_y(Alignment::Center);

            if *cat == FileCategory::Pdf {
                row_content = row_content.push(
                    button(text("Ver lista de PDFs").size(12).font(FONT_SEMIBOLD))
                        .padding([6, 12])
                        .style(styles::link_action_button)
                        .on_press(Message::SwitchFolderSubTab(FolderSubTab::PdfList)),
                );
            } else {
                row_content = row_content.push(space::horizontal().width(115));
            }

            col = col.push(container(row_content).padding([14, 16]).width(Length::Fill));
        }

        container(
            column![
                container(
                    text("Distribución por tipo de archivo")
                        .size(15)
                        .font(FONT_SEMIBOLD)
                        .color(c.on_surface)
                )
                .padding([14, 16])
                .width(Length::Fill)
                .style(styles::table_header_bar),
                rule::horizontal(1).style(styles::hairline_rule),
                scrollable(col).height(Length::Fill).width(Length::Fill),
            ]
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(styles::panel_lowest)
        .into()
    }

    fn view_pdf_list<'a>(
        &'a self,
        res: &'a ScanResult,
        c: styles::PaletteColors,
    ) -> Element<'a, Message> {
        let q = self.pdf_search.trim().to_ascii_lowercase();
        let filtered: Vec<&FileEntryInfo> = res
            .pdf_files
            .iter()
            .filter(|f| {
                q.is_empty()
                    || f.name.to_ascii_lowercase().contains(&q)
                    || f.path.to_string_lossy().to_ascii_lowercase().contains(&q)
            })
            .collect();

        let search = row![
            container(
                row![
                    svg_icon(IconKind::Search, 16.0, c.on_surface_variant),
                    text_input("Buscar archivo PDF...", &self.pdf_search)
                        .on_input(Message::PdfSearchChanged)
                        .size(14)
                        .padding([8, 4])
                        .style(|t, _s| {
                            let c = styles::colors(t);
                            text_input::Style {
                                background: iced::Background::Color(Color::TRANSPARENT),
                                border: iced::Border::default(),
                                icon: c.on_surface_variant,
                                placeholder: c.on_surface_variant,
                                value: c.on_surface,
                                selection: c.primary_container,
                            }
                        }),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding([2, 12])
            .width(Length::FillPortion(3))
            .style(styles::panel_lowest),
            space::horizontal(),
            text(format!(
                "{} PDFs (>= 50 KB) ordenados por tamaño",
                filtered.len()
            ))
            .size(12)
            .font(FONT_MONO)
            .color(c.on_surface_variant),
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        let mut list = column![].spacing(0).width(Length::Fill);
        for (idx, pdf) in filtered.iter().enumerate() {
            if idx > 0 {
                list = list.push(rule::horizontal(1).style(styles::hairline_rule));
            }
            let p = pdf.path.clone();
            list = list.push(
                container(
                    row![
                        container(svg_icon(IconKind::Document, 16.0, c.primary))
                            .width(32)
                            .height(32)
                            .center_x(32)
                            .center_y(32)
                            .style(move |_| styles::badge_box(
                                c.primary_container,
                                c.primary,
                                None
                            )),
                        column![
                            text(&pdf.name)
                                .size(14)
                                .font(FONT_SEMIBOLD)
                                .color(c.on_surface),
                            text(pdf.path.to_string_lossy().to_string())
                                .size(12)
                                .font(FONT_MONO)
                                .color(c.on_surface_variant),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        text(format_bytes(pdf.size))
                            .size(13)
                            .font(FONT_MONO)
                            .color(c.on_surface),
                        button(
                            row![
                                svg_icon(IconKind::FolderOpen, 14.0, c.primary),
                                text(REVEAL_LABEL).size(12).font(FONT_SEMIBOLD),
                            ]
                            .spacing(6)
                            .align_y(Alignment::Center),
                        )
                        .padding([6, 10])
                        .style(styles::link_action_button)
                        .on_press(Message::RevealFile(p)),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                )
                .padding([11, 16])
                .width(Length::Fill),
            );
        }

        let table_card = container(
            scrollable(list).height(Length::Fill).width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(styles::panel_lowest);

        column![search, table_card]
            .spacing(12)
            .height(Length::Fill)
            .into()
    }

    fn view_duplicates_tab<'a>(
        &'a self,
        res: &'a ScanResult,
        c: styles::PaletteColors,
    ) -> Element<'a, Message> {
        let sub_nav = row![
            subtab_btn(
                format!("Duplicados exactos ({})", res.duplicates.len()),
                self.dup_subtab == DupSubTab::ExactDuplicates,
                Message::SwitchDupSubTab(DupSubTab::ExactDuplicates),
            ),
            subtab_btn(
                format!("Nombres similares ({})", res.similar_files.len()),
                self.dup_subtab == DupSubTab::SimilarNames,
                Message::SwitchDupSubTab(DupSubTab::SimilarNames),
            ),
            subtab_btn(
                format!("Archivos más pesados ({})", res.heavy_files.len()),
                self.dup_subtab == DupSubTab::HeavyFiles,
                Message::SwitchDupSubTab(DupSubTab::HeavyFiles),
            ),
        ]
        .spacing(8);

        let body: Element<'a, Message> = match self.dup_subtab {
            DupSubTab::ExactDuplicates => self.view_exact_duplicates(res, c),
            DupSubTab::SimilarNames => self.view_similar_files(res, c),
            DupSubTab::HeavyFiles => self.view_heavy_files(res, c),
        };

        column![sub_nav, body].spacing(14).height(Length::Fill).into()
    }

    fn view_exact_duplicates<'a>(
        &'a self,
        res: &'a ScanResult,
        c: styles::PaletteColors,
    ) -> Element<'a, Message> {
        if res.duplicates.is_empty() {
            return container(
                text("No se detectaron archivos idénticos repetidos (>= 512 KB).")
                    .size(14)
                    .color(c.on_surface_variant),
            )
            .padding(24)
            .width(Length::Fill)
            .style(styles::panel_lowest)
            .into();
        }

        let total_wasted: u64 = res.duplicates.iter().map(|d| d.wasted_bytes).sum();
        let header = container(
            row![
                text(format!(
                    "{} grupos de duplicados exactos ({} recuperables)",
                    res.duplicates.len(),
                    format_bytes(total_wasted)
                ))
                .size(14)
                .font(FONT_SEMIBOLD)
                .color(c.on_surface),
                space::horizontal(),
                text("Verificados con hash BLAKE3")
                    .size(12)
                    .font(FONT_MONO)
                    .color(c.on_surface_variant),
            ]
            .align_y(Alignment::Center),
        )
        .padding([12, 16])
        .width(Length::Fill)
        .style(styles::table_header_bar);

        let mut col = column![].spacing(0).width(Length::Fill);
        for (idx, grp) in res.duplicates.iter().enumerate() {
            if idx > 0 {
                col = col.push(rule::horizontal(1).style(styles::hairline_rule));
            }
            let fname = grp
                .paths
                .first()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or("Archivo duplicado")
                .to_string();

            let mut paths_col = column![].spacing(6);
            for path in &grp.paths {
                let p = path.clone();
                paths_col = paths_col.push(
                    row![
                        text(path.to_string_lossy().to_string())
                            .size(12)
                            .font(FONT_MONO)
                            .color(c.on_surface_variant)
                            .width(Length::Fill),
                        button(
                            row![
                                svg_icon(IconKind::FolderOpen, 14.0, c.primary),
                                text(REVEAL_LABEL).size(12).font(FONT_SEMIBOLD),
                            ]
                            .spacing(5)
                            .align_y(Alignment::Center),
                        )
                        .padding([4, 8])
                        .style(styles::link_action_button)
                        .on_press(Message::RevealFile(p)),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                );
            }

            col = col.push(
                container(
                    column![
                        row![
                            container(
                                text(format!("{} copias", grp.paths.len()))
                                    .size(11)
                                    .font(FONT_MONO)
                                    .color(c.on_error_container)
                            )
                            .padding([3, 8])
                            .style(move |_| styles::badge_box(
                                c.error_container,
                                c.on_error_container,
                                None
                            )),
                            text(fname)
                                .size(14)
                                .font(FONT_SEMIBOLD)
                                .color(c.on_surface)
                                .width(Length::Fill),
                            text(format!(
                                "{} c/u · {} extra",
                                format_bytes(grp.file_size),
                                format_bytes(grp.wasted_bytes)
                            ))
                            .size(13)
                            .font(FONT_MONO)
                            .color(c.error),
                        ]
                        .spacing(10)
                        .align_y(Alignment::Center),
                        paths_col,
                    ]
                    .spacing(10),
                )
                .padding([14, 16])
                .width(Length::Fill),
            );
        }

        container(
            column![
                header,
                rule::horizontal(1).style(styles::hairline_rule),
                scrollable(col).height(Length::Fill).width(Length::Fill),
            ]
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(styles::panel_lowest)
        .into()
    }

    fn view_similar_files<'a>(
        &'a self,
        res: &'a ScanResult,
        c: styles::PaletteColors,
    ) -> Element<'a, Message> {
        if res.similar_files.is_empty() {
            return container(
                text("No se detectaron archivos con nombres similares o versiones repetidas (>= 512 KB).")
                    .size(14)
                    .color(c.on_surface_variant),
            )
            .padding(24)
            .width(Length::Fill)
            .style(styles::panel_lowest)
            .into();
        }

        let mut col = column![].spacing(0).width(Length::Fill);
        for (idx, grp) in res.similar_files.iter().enumerate() {
            if idx > 0 {
                col = col.push(rule::horizontal(1).style(styles::hairline_rule));
            }
            let mut files_col = column![].spacing(6);
            for f in &grp.files {
                let p = f.path.clone();
                files_col = files_col.push(
                    row![
                        column![
                            text(&f.name)
                                .size(13)
                                .font(FONT_SEMIBOLD)
                                .color(c.on_surface),
                            text(f.path.to_string_lossy().to_string())
                                .size(11)
                                .font(FONT_MONO)
                                .color(c.on_surface_variant),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        text(format_bytes(f.size))
                            .size(12)
                            .font(FONT_MONO)
                            .color(c.on_surface),
                        button(
                            row![
                                svg_icon(IconKind::FolderOpen, 14.0, c.primary),
                                text(REVEAL_LABEL).size(12).font(FONT_SEMIBOLD),
                            ]
                            .spacing(5)
                            .align_y(Alignment::Center),
                        )
                        .padding([4, 8])
                        .style(styles::link_action_button)
                        .on_press(Message::RevealFile(p)),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                );
            }

            col = col.push(
                container(
                    column![
                        row![
                            container(
                                text(format!("{} similares", grp.files.len()))
                                    .size(11)
                                    .font(FONT_MONO)
                                    .color(c.on_primary_container)
                            )
                            .padding([3, 8])
                            .style(move |_| styles::badge_box(
                                c.primary_container,
                                c.on_primary_container,
                                None
                            )),
                            text(format!("{}.{}", grp.base_name, grp.extension))
                                .size(14)
                                .font(FONT_SEMIBOLD)
                                .color(c.on_surface)
                                .width(Length::Fill),
                            text(format!("Total grupo: {}", format_bytes(grp.total_bytes)))
                                .size(13)
                                .font(FONT_MONO)
                                .color(c.primary),
                        ]
                        .spacing(10)
                        .align_y(Alignment::Center),
                        files_col,
                    ]
                    .spacing(10),
                )
                .padding([14, 16])
                .width(Length::Fill),
            );
        }

        container(scrollable(col).height(Length::Fill).width(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(styles::panel_lowest)
            .into()
    }

    fn view_heavy_files<'a>(
        &'a self,
        res: &'a ScanResult,
        c: styles::PaletteColors,
    ) -> Element<'a, Message> {
        let q = self.heavy_search.trim().to_ascii_lowercase();
        let filtered: Vec<&FileEntryInfo> = res
            .heavy_files
            .iter()
            .filter(|f| {
                let cat_ok = match self.heavy_filter {
                    HeavyFilter::All => true,
                    HeavyFilter::Pdf => f.category == FileCategory::Pdf,
                    HeavyFilter::Videos => f.category == FileCategory::Videos,
                    HeavyFilter::Installers => f.category == FileCategory::InstallersAndArchives,
                };
                if !cat_ok {
                    return false;
                }
                q.is_empty()
                    || f.name.to_ascii_lowercase().contains(&q)
                    || f.path.to_string_lossy().to_ascii_lowercase().contains(&q)
            })
            .collect();

        let filters = row![
            subtab_btn(
                "Todos",
                self.heavy_filter == HeavyFilter::All,
                Message::SetHeavyFilter(HeavyFilter::All),
            ),
            subtab_btn(
                "Solo PDF",
                self.heavy_filter == HeavyFilter::Pdf,
                Message::SetHeavyFilter(HeavyFilter::Pdf),
            ),
            subtab_btn(
                "Videos",
                self.heavy_filter == HeavyFilter::Videos,
                Message::SetHeavyFilter(HeavyFilter::Videos),
            ),
            subtab_btn(
                "Instaladores / ZIP",
                self.heavy_filter == HeavyFilter::Installers,
                Message::SetHeavyFilter(HeavyFilter::Installers),
            ),
            container(
                row![
                    svg_icon(IconKind::Search, 15.0, c.on_surface_variant),
                    text_input("Filtrar por nombre o ruta...", &self.heavy_search)
                        .on_input(Message::HeavySearchChanged)
                        .size(13)
                        .padding([7, 4])
                        .style(|t, _s| {
                            let c = styles::colors(t);
                            text_input::Style {
                                background: iced::Background::Color(Color::TRANSPARENT),
                                border: iced::Border::default(),
                                icon: c.on_surface_variant,
                                placeholder: c.on_surface_variant,
                                value: c.on_surface,
                                selection: c.primary_container,
                            }
                        }),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([1, 10])
            .width(Length::Fill)
            .style(styles::panel_lowest),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let mut list = column![].spacing(0).width(Length::Fill);
        for (idx, f) in filtered.iter().enumerate() {
            if idx > 0 {
                list = list.push(rule::horizontal(1).style(styles::hairline_rule));
            }
            let p = f.path.clone();
            let (cat_icon, tint) = category_visuals(f.category, c);
            list = list.push(
                container(
                    row![
                        container(svg_icon(cat_icon, 16.0, tint))
                            .width(32)
                            .height(32)
                            .center_x(32)
                            .center_y(32)
                            .style(move |_| styles::badge_box(
                                c.surface_container,
                                tint,
                                Some(c.outline_variant),
                            )),
                        column![
                            text(&f.name)
                                .size(14)
                                .font(FONT_SEMIBOLD)
                                .color(c.on_surface),
                            text(f.path.to_string_lossy().to_string())
                                .size(12)
                                .font(FONT_MONO)
                                .color(c.on_surface_variant),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        text(format_bytes(f.size))
                            .size(13)
                            .font(FONT_MONO)
                            .color(c.on_surface),
                        button(
                            row![
                                svg_icon(IconKind::FolderOpen, 14.0, c.primary),
                                text(REVEAL_LABEL).size(12).font(FONT_SEMIBOLD),
                            ]
                            .spacing(5)
                            .align_y(Alignment::Center),
                        )
                        .padding([6, 10])
                        .style(styles::link_action_button)
                        .on_press(Message::RevealFile(p)),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                )
                .padding([11, 16])
                .width(Length::Fill),
            );
        }

        let table_card = container(
            scrollable(list).height(Length::Fill).width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(styles::panel_lowest);

        column![filters, table_card]
            .spacing(12)
            .height(Length::Fill)
            .into()
    }
}

fn aside_feature_row<'a>(
    kind: IconKind,
    tint: Color,
    title: &'a str,
    desc: &'a str,
    c: styles::PaletteColors,
) -> Element<'a, Message> {
    row![
        container(svg_icon(kind, 18.0, tint)).padding([2, 0]),
        column![
            text(title)
                .size(14)
                .font(FONT_SEMIBOLD)
                .color(c.on_surface),
            text(desc).size(13).color(c.on_surface_variant),
        ]
        .spacing(2),
    ]
    .spacing(12)
    .align_y(Alignment::Start)
    .into()
}

fn metric_card<'a>(
    label: &'a str,
    value: String,
    val_color: Color,
    c: styles::PaletteColors,
) -> Element<'a, Message> {
    container(
        column![
            text(label)
                .size(12)
                .font(FONT_SEMIBOLD)
                .color(c.on_surface_variant),
            text(value).size(30).font(FONT_BOLD).color(val_color),
        ]
        .spacing(4),
    )
    .padding(16)
    .width(Length::Fill)
    .style(styles::panel_lowest)
    .into()
}

fn kpi_card<'a>(
    title: &'a str,
    value: String,
    subtitle: String,
    icon_kind: IconKind,
    icon_color: Color,
    value_color: Color,
    c: styles::PaletteColors,
) -> Element<'a, Message> {
    container(
        column![
            row![
                text(title)
                    .size(12)
                    .font(FONT_SEMIBOLD)
                    .color(c.on_surface_variant),
                space::horizontal(),
                svg_icon(icon_kind, 17.0, icon_color),
            ]
            .align_y(Alignment::Center),
            column![
                text(value)
                    .size(22)
                    .font(FONT_BOLD)
                    .color(value_color),
                text(subtitle)
                    .size(12)
                    .color(c.on_surface_variant),
            ]
            .spacing(2),
        ]
        .spacing(10),
    )
    .padding(16)
    .width(Length::Fill)
    .style(styles::panel_lowest)
    .into()
}

fn underline_tab<'a>(
    label: impl Into<String>,
    active: bool,
    msg: Message,
    c: styles::PaletteColors,
) -> Element<'a, Message> {
    let indicator_color = if active { c.primary } else { Color::TRANSPARENT };
    button(
        column![
            text(label.into()).size(14).font(FONT_SEMIBOLD),
            container(space::horizontal())
                .width(Length::Fill)
                .height(2)
                .style(move |_| container::Style {
                    background: Some(iced::Background::Color(indicator_color)),
                    ..Default::default()
                }),
        ]
        .spacing(10),
    )
    .padding([4, 0])
    .style(move |t, s| styles::transparent_tab_button(t, s, active))
    .on_press(msg)
    .into()
}

fn subtab_btn<'a>(
    label: impl Into<String>,
    active: bool,
    msg: Message,
) -> Element<'a, Message> {
    button(text(label.into()).size(12).font(FONT_SEMIBOLD))
        .padding([7, 13])
        .style(move |t, s| styles::subtab_button(t, s, active))
        .on_press(msg)
        .into()
}

fn fallback_app_badge<'a>(app: &AppEntry, c: styles::PaletteColors) -> Element<'a, Message> {
    let lower = app.name.to_ascii_lowercase();
    let (bg, fg, icon_opt) = if lower.contains("docker") || lower.contains("container") {
        (c.tertiary_container, c.on_tertiary_container, Some(IconKind::Archive))
    } else if lower.contains("code")
        || lower.contains("studio")
        || lower.contains("rust")
        || lower.contains("python")
        || lower.contains("git")
    {
        (c.surface_container, c.on_surface, Some(IconKind::Code))
    } else if lower.contains("scoop")
        || lower.contains("npm")
        || lower.contains("cargo")
        || lower.contains("terminal")
    {
        (c.surface_container, c.on_surface, Some(IconKind::Terminal))
    } else {
        (c.secondary_container, c.on_secondary_container, None)
    };

    let content: Element<'a, Message> = if let Some(kind) = icon_opt {
        svg_icon(kind, 18.0, fg)
    } else {
        text(app_initials(&app.name))
            .size(13)
            .font(FONT_MONO)
            .color(fg)
            .into()
    };

    container(content)
        .width(36)
        .height(36)
        .center_x(36)
        .center_y(36)
        .style(move |_| styles::badge_box(bg, fg, None))
        .into()
}

fn category_visuals(cat: FileCategory, c: styles::PaletteColors) -> (IconKind, Color) {
    match cat {
        FileCategory::Pdf => (IconKind::Document, c.primary),
        FileCategory::Documents => (IconKind::Document, c.secondary),
        FileCategory::Videos => (IconKind::Video, c.error),
        FileCategory::Images => (IconKind::Image, c.tertiary),
        FileCategory::Audio => (IconKind::Audio, c.secondary),
        FileCategory::InstallersAndArchives => (IconKind::Archive, c.primary),
        FileCategory::CodeAndData => (IconKind::Code, c.tertiary),
        FileCategory::Other => (IconKind::File, c.on_surface_variant),
    }
}

fn app_initials(name: &str) -> String {
    let mut out = String::new();
    for word in name.split_whitespace() {
        if let Some(ch) = word.chars().find(|c| c.is_alphanumeric()) {
            out.push(ch.to_ascii_uppercase());
            if out.len() >= 2 {
                break;
            }
        }
    }
    if out.is_empty() {
        "AP".to_string()
    } else {
        out
    }
}

fn truncate_middle(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_string();
    }
    let keep = (max_chars.saturating_sub(3)) / 2;
    let start: String = s.chars().take(keep).collect();
    let end: String = s.chars().skip(count - keep).collect();
    format!("{}...{}", start, end)
}
