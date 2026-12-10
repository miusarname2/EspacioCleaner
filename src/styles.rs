use iced::widget::overlay::menu;
use iced::widget::{button, container, pick_list, progress_bar, text_input};
use iced::{Background, Border, Color, Shadow, Theme};

#[derive(Debug, Clone, Copy)]
pub struct PaletteColors {
    pub primary: Color,
    pub on_primary: Color,
    pub primary_container: Color,
    pub on_primary_container: Color,
    pub secondary: Color,
    pub secondary_container: Color,
    pub on_secondary_container: Color,
    pub tertiary: Color,
    pub tertiary_container: Color,
    pub on_tertiary_container: Color,
    pub error: Color,
    pub error_container: Color,
    pub on_error_container: Color,
    pub surface: Color,
    pub surface_lowest: Color,
    pub surface_low: Color,
    pub surface_container: Color,
    pub surface_high: Color,
    pub surface_highest: Color,
    pub on_surface: Color,
    pub on_surface_variant: Color,
    pub outline_variant: Color,
}

pub fn colors(theme: &Theme) -> PaletteColors {
    match theme {
        Theme::Light => PaletteColors {
            primary: Color::from_rgb8(0x88, 0x33, 0x0E),
            on_primary: Color::WHITE,
            primary_container: Color::from_rgb8(0xFF, 0xDB, 0xCF),
            on_primary_container: Color::from_rgb8(0x38, 0x0D, 0x00),
            secondary: Color::from_rgb8(0x49, 0x66, 0x38),
            secondary_container: Color::from_rgb8(0xD8, 0xFB, 0xBF),
            on_secondary_container: Color::from_rgb8(0x1C, 0x37, 0x0E),
            tertiary: Color::from_rgb8(0x00, 0x55, 0x6B),
            tertiary_container: Color::from_rgb8(0xDE, 0xF4, 0xFF),
            on_tertiary_container: Color::from_rgb8(0x00, 0x1F, 0x29),
            error: Color::from_rgb8(0xBA, 0x1A, 0x1A),
            error_container: Color::from_rgb8(0xFF, 0xDA, 0xD6),
            on_error_container: Color::from_rgb8(0x41, 0x00, 0x02),
            surface: Color::from_rgb8(0xFA, 0xF7, 0xF2),
            surface_lowest: Color::WHITE,
            surface_low: Color::from_rgb8(0xF4, 0xF0, 0xE8),
            surface_container: Color::from_rgb8(0xED, 0xE8, 0xDE),
            surface_high: Color::from_rgb8(0xE4, 0xDF, 0xD4),
            surface_highest: Color::from_rgb8(0xDA, 0xD4, 0xC8),
            on_surface: Color::from_rgb8(0x1F, 0x1B, 0x18),
            on_surface_variant: Color::from_rgb8(0x59, 0x52, 0x4B),
            outline_variant: Color::from_rgb8(0xD6, 0xCF, 0xC4),
        },
        _ => PaletteColors {
            primary: Color::from_rgb8(0xFF, 0xB5, 0x9B),
            on_primary: Color::from_rgb8(0x5B, 0x1B, 0x00),
            primary_container: Color::from_rgb8(0x7E, 0x2C, 0x06),
            on_primary_container: Color::from_rgb8(0xFF, 0xDB, 0xCF),
            secondary: Color::from_rgb8(0xAE, 0xD1, 0x98),
            secondary_container: Color::from_rgb8(0x32, 0x4E, 0x22),
            on_secondary_container: Color::from_rgb8(0xD8, 0xFB, 0xBF),
            tertiary: Color::from_rgb8(0x81, 0xD1, 0xF0),
            tertiary_container: Color::from_rgb8(0x00, 0x4D, 0x62),
            on_tertiary_container: Color::from_rgb8(0xDE, 0xF4, 0xFF),
            error: Color::from_rgb8(0xFF, 0xB4, 0xAB),
            error_container: Color::from_rgb8(0x93, 0x00, 0x0A),
            on_error_container: Color::from_rgb8(0xFF, 0xDA, 0xD6),
            surface: Color::from_rgb8(0x16, 0x14, 0x12),
            surface_lowest: Color::from_rgb8(0x11, 0x0F, 0x0D),
            surface_low: Color::from_rgb8(0x1D, 0x1B, 0x18),
            surface_container: Color::from_rgb8(0x24, 0x21, 0x1D),
            surface_high: Color::from_rgb8(0x2C, 0x29, 0x24),
            surface_highest: Color::from_rgb8(0x36, 0x32, 0x2C),
            on_surface: Color::from_rgb8(0xF0, 0xEA, 0xE1),
            on_surface_variant: Color::from_rgb8(0xB8, 0xAF, 0xA4),
            outline_variant: Color::from_rgb8(0x3D, 0x38, 0x32),
        },
    }
}

pub fn app_shell_bg(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.on_surface),
        ..Default::default()
    }
}

pub fn header_bar(theme: &Theme) -> container::Style {
    let c = colors(theme);
    let bg = match theme {
        Theme::Light => c.surface_lowest,
        _ => c.surface_low,
    };
    container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: c.outline_variant,
            width: 0.0,
            radius: 0.0.into(),
        },
        text_color: Some(c.on_surface),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn hairline_rule(theme: &Theme) -> iced::widget::rule::Style {
    let c = colors(theme);
    iced::widget::rule::Style {
        color: c.outline_variant,
        radius: 0.0.into(),
        fill_mode: iced::widget::rule::FillMode::Full,
        snap: true,
    }
}

pub fn panel_lowest(theme: &Theme) -> container::Style {
    let c = colors(theme);
    let bg = match theme {
        Theme::Light => c.surface_lowest,
        _ => c.surface_container,
    };
    container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: c.outline_variant,
            width: 1.0,
            radius: 6.0.into(),
        },
        text_color: Some(c.on_surface),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn panel_low(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.surface_low)),
        border: Border {
            color: c.outline_variant,
            width: 1.0,
            radius: 6.0.into(),
        },
        text_color: Some(c.on_surface),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn path_inspector_box(theme: &Theme) -> container::Style {
    let c = colors(theme);
    let bg = match theme {
        Theme::Light => c.surface_low,
        _ => c.surface_lowest,
    };
    container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: c.outline_variant,
            width: 1.0,
            radius: 6.0.into(),
        },
        text_color: Some(c.on_surface),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn table_header_bar(theme: &Theme) -> container::Style {
    let c = colors(theme);
    let bg = match theme {
        Theme::Light => c.surface_low,
        _ => c.surface_high,
    };
    container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(c.on_surface_variant),
        ..Default::default()
    }
}

pub fn badge_box(bg: Color, fg: Color, border_color: Option<Color>) -> container::Style {
    container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: border_color.unwrap_or(Color::TRANSPARENT),
            width: if border_color.is_some() { 1.0 } else { 0.0 },
            radius: 4.0.into(),
        },
        text_color: Some(fg),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn dot_badge(color: Color) -> container::Style {
    container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 9999.0.into(),
        },
        ..Default::default()
    }
}

pub fn drive_card(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    let c = colors(theme);
    let base_bg = match theme {
        Theme::Light => c.surface_lowest,
        _ => c.surface_container,
    };
    let hover_bg = match theme {
        Theme::Light => c.surface_low,
        _ => c.surface_high,
    };
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => hover_bg,
        _ => base_bg,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: c.on_surface,
        border: Border {
            color: if selected {
                c.primary
            } else {
                c.outline_variant
            },
            width: if selected { 2.0 } else { 1.0 },
            radius: 6.0.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn primary_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => Color { a: 0.9, ..c.primary },
        _ => c.primary,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: c.on_primary,
        border: Border {
            color: c.primary,
            width: 1.0,
            radius: 6.0.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn secondary_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let base_bg = match theme {
        Theme::Light => c.surface_lowest,
        _ => c.surface_container,
    };
    let hover_bg = match theme {
        Theme::Light => c.surface_low,
        _ => c.surface_high,
    };
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => hover_bg,
        _ => base_bg,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: c.on_surface,
        border: Border {
            color: c.outline_variant,
            width: 1.0,
            radius: 6.0.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn subtab_button(theme: &Theme, status: button::Status, active: bool) -> button::Style {
    let c = colors(theme);
    let bg = if active {
        c.primary_container
    } else {
        match status {
            button::Status::Hovered | button::Status::Pressed => c.surface_container,
            _ => match theme {
                Theme::Light => c.surface_lowest,
                _ => c.surface_container,
            },
        }
    };
    let fg = if active {
        c.on_primary_container
    } else {
        c.on_surface_variant
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: fg,
        border: Border {
            color: if active {
                c.primary
            } else {
                c.outline_variant
            },
            width: 1.0,
            radius: 6.0.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn row_toggle_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let hover_bg = match theme {
        Theme::Light => c.surface_low,
        _ => c.surface_high,
    };
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => hover_bg,
        _ => Color::TRANSPARENT,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: c.on_surface,
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn transparent_tab_button(theme: &Theme, status: button::Status, active: bool) -> button::Style {
    let c = colors(theme);
    let fg = if active {
        c.primary
    } else {
        match status {
            button::Status::Hovered | button::Status::Pressed => c.on_surface,
            _ => c.on_surface_variant,
        }
    };
    button::Style {
        background: None,
        text_color: fg,
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn link_action_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => c.primary_container,
        _ => Color::TRANSPARENT,
    };
    let fg = match status {
        button::Status::Hovered | button::Status::Pressed => c.on_primary_container,
        _ => c.primary,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: fg,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 4.0.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn bar_style(theme: &Theme, bar_color: Color) -> progress_bar::Style {
    let c = colors(theme);
    let track = match theme {
        Theme::Light => c.surface_high,
        _ => c.surface_highest,
    };
    progress_bar::Style {
        background: Background::Color(track),
        bar: Background::Color(bar_color),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 9999.0.into(),
        },
    }
}

pub fn clean_input_style(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let c = colors(theme);
    let bg = match theme {
        Theme::Light => c.surface_lowest,
        _ => c.surface_container,
    };
    let border_color = match status {
        text_input::Status::Focused { .. } => c.primary,
        text_input::Status::Hovered => c.on_surface_variant,
        _ => c.outline_variant,
    };
    text_input::Style {
        background: Background::Color(bg),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 6.0.into(),
        },
        icon: c.on_surface_variant,
        placeholder: c.on_surface_variant,
        value: c.on_surface,
        selection: c.primary_container,
    }
}

pub fn clean_pick_list_style(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let c = colors(theme);
    let bg = match status {
        pick_list::Status::Hovered | pick_list::Status::Opened { .. } => match theme {
            Theme::Light => c.surface_low,
            _ => c.surface_high,
        },
        _ => match theme {
            Theme::Light => c.surface_lowest,
            _ => c.surface_container,
        },
    };
    let border_color = match status {
        pick_list::Status::Opened { .. } => c.primary,
        _ => c.outline_variant,
    };
    pick_list::Style {
        text_color: c.on_surface,
        placeholder_color: c.on_surface_variant,
        handle_color: c.on_surface_variant,
        background: Background::Color(bg),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 6.0.into(),
        },
    }
}

pub fn clean_menu_style(theme: &Theme) -> menu::Style {
    let c = colors(theme);
    let bg = match theme {
        Theme::Light => c.surface_lowest,
        _ => c.surface_container,
    };
    menu::Style {
        background: Background::Color(bg),
        border: Border {
            color: c.outline_variant,
            width: 1.0,
            radius: 6.0.into(),
        },
        text_color: c.on_surface,
        selected_text_color: c.on_primary_container,
        selected_background: Background::Color(c.primary_container),
        shadow: Shadow::default(),
    }
}
