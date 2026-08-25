use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Margin},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, BorderType, Borders, Cell, Clear, Paragraph, Row, Scrollbar, ScrollbarOrientation,
        ScrollbarState, Table, TableState,
    },
};

use crate::app::{App, Screen};

pub fn render(frame: &mut Frame, app: &App) {
    render_list(frame, app);

    match &app.screen {
        Screen::List => {}
        Screen::Form {
            editing,
            draft,
            field,
            error,
        } => {
            render_modal_overlay(frame, app);
            render_form(
                frame,
                app,
                editing.is_some(),
                draft,
                *field,
                error.as_deref(),
            )
        }
        Screen::ConfirmDelete => {
            render_modal_overlay(frame, app);
            render_delete_confirmation(frame, app)
        }
        Screen::ConfirmQuit => {
            render_modal_overlay(frame, app);
            render_confirmation(
                frame,
                app,
                tr(app.language, " Confirmar salida ", " Confirm exit "),
                tr(app.language, "¿Salir de ssh-tui?", "Exit ssh-tui?"),
            )
        }
        Screen::ConfirmConnect { index } => {
            render_modal_overlay(frame, app);
            render_confirmation(
                frame,
                app,
                tr(app.language, " Confirmar conexión ", " Confirm connection "),
                &format!(
                    "{} \"{}\"?",
                    tr(app.language, "¿Conectar a", "Connect to"),
                    app.sessions[*index].name
                ),
            )
        }
        Screen::ThemeSelect { selected } => {
            render_modal_overlay(frame, app);
            render_theme_selection(frame, app, *selected)
        }
        Screen::Settings {
            selected_option,
            language,
            connection_target,
            sort_by_usage,
            rounded_corners,
        } => {
            render_modal_overlay(frame, app);
            render_settings(
                frame,
                app,
                *selected_option,
                *language,
                *connection_target,
                *sort_by_usage,
                *rounded_corners,
            )
        }
    }
}

fn render_modal_overlay(frame: &mut Frame, app: &App) {
    let palette = app.theme.palette();
    frame.render_widget(
        Block::default().style(
            Style::default()
                .fg(palette.muted)
                .bg(palette.background)
                .add_modifier(Modifier::DIM),
        ),
        frame.area(),
    );
}

fn render_list(frame: &mut Frame, app: &App) {
    let palette = app.theme.palette();
    let panel_style = Style::default()
        .bg(palette.background)
        .fg(palette.foreground);
    let main_panel = Block::default()
        .title(format!(
            " {} - {} ",
            tr(app.language, "Sesiones SSH", "SSH Sessions"),
            app.theme.label()
        ))
        .borders(Borders::ALL)
        .border_type(border_type(app.rounded_corners))
        .border_style(Style::default().fg(palette.border))
        .title_style(
            Style::default()
                .fg(palette.header)
                .add_modifier(Modifier::BOLD),
        )
        .style(panel_style);
    let content_area = main_panel.inner(frame.area());
    frame.render_widget(main_panel, frame.area());

    let search_height = if app.filter_error.is_some() { 5 } else { 4 };
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(search_height),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(content_area);
    let cursor = if app.filter_active { "▌" } else { "" };
    let mut search_lines = vec![
        Line::from(vec![
            Span::styled(" 🔍 ", Style::default().fg(palette.header)),
            Span::styled(
                format!("{}{}", app.filter, cursor),
                Style::default().fg(palette.foreground),
            ),
        ]),
        Line::from(Span::styled(
            tr(
                app.language,
                " Para filtrar por columna use el formato '/columna filtro' ",
                " Filter a column with the format '/column filter' ",
            ),
            Style::default().fg(palette.muted),
        )),
    ];
    if let Some(error) = &app.filter_error {
        search_lines.push(Line::from(Span::styled(
            error,
            Style::default().fg(palette.error),
        )));
    }
    let search = Paragraph::new(search_lines)
        .block(
            Block::default()
                .title(tr(app.language, " Filtrar sesiones ", " Filter sessions "))
                .borders(Borders::ALL)
                .border_type(border_type(app.rounded_corners))
                .border_style(Style::default().fg(if app.filter_error.is_some() {
                    palette.error
                } else if app.filter_active {
                    palette.header
                } else {
                    palette.border
                })),
        )
        .style(
            Style::default()
                .fg(palette.foreground)
                .bg(palette.background),
        );
    frame.render_widget(search, layout[0]);

    let filtered_indices = app.filtered_session_indices();
    let filtered_count = filtered_indices.len();
    let maximum_usage = app
        .sessions
        .iter()
        .map(|session| session.usage_count)
        .max()
        .unwrap_or(0);
    let selected_row = filtered_indices
        .iter()
        .position(|index| *index == app.selected);
    let rows: Vec<Row> = filtered_indices
        .into_iter()
        .map(|index| (index, &app.sessions[index]))
        .map(|(index, session)| {
            let style = if index == app.selected {
                Style::default()
                    .fg(palette.selected_foreground)
                    .bg(palette.selected_background)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(palette.foreground)
            };
            Row::new(vec![
                Cell::from((index + 1).to_string()),
                Cell::from(session.name.clone()),
                Cell::from(session.host.clone()),
                Cell::from(session.user.clone()),
                Cell::from(session.port.to_string()),
                Cell::from(session.identity_file.as_deref().unwrap_or("-").to_owned()),
                Cell::from(session.description.clone()),
                usage_cell(session.usage_count, maximum_usage, palette.error),
            ])
            .style(style)
        })
        .collect();
    let header = Row::new(vec![
        "#",
        tr(app.language, "NOMBRE", "NAME"),
        "HOST",
        tr(app.language, "USUARIO", "USER"),
        tr(app.language, "PUERTO", "PORT"),
        tr(app.language, "IDENTIDAD", "IDENTITY"),
        tr(app.language, "DESCRIPCIÓN", "DESCRIPTION"),
        tr(app.language, "USO", "USAGE"),
    ])
    .style(
        Style::default()
            .fg(palette.header)
            .add_modifier(Modifier::BOLD),
    )
    .top_margin(1)
    .bottom_margin(1);
    let table = Table::new(
        rows,
        [
            Constraint::Length(4),
            Constraint::Percentage(20),
            Constraint::Percentage(25),
            Constraint::Percentage(15),
            Constraint::Length(8),
            Constraint::Percentage(12),
            Constraint::Percentage(15),
            Constraint::Length(16),
        ],
    )
    .header(header)
    .column_spacing(1)
    .style(Style::default().bg(palette.background))
    .block(
        Block::default()
            .title(format!(
                "{} ({}: {} / {}: {filtered_count}) ",
                tr(app.language, "Listado de sesiones", "Session list"),
                tr(app.language, "Total", "Total"),
                app.sessions.len(),
                tr(app.language, "Filtradas", "Filtered")
            ))
            .borders(Borders::ALL)
            .border_type(border_type(app.rounded_corners))
            .border_style(Style::default().fg(if app.filter_active {
                palette.border
            } else {
                palette.header
            }))
            .style(panel_style),
    );
    let mut table_state = TableState::default().with_selected(selected_row);
    frame.render_stateful_widget(table, layout[1], &mut table_state);
    let header_line_area = ratatui::layout::Rect {
        x: layout[1].x.saturating_add(1),
        width: layout[1].width.saturating_sub(2),
        height: 1,
        y: layout[1].y.saturating_add(1),
    };
    let header_bottom_line_area = ratatui::layout::Rect {
        y: header_line_area.y.saturating_add(2),
        ..header_line_area
    };
    let header_line_style = Style::default().fg(palette.border);
    frame.render_widget(
        Block::default()
            .borders(Borders::TOP)
            .border_style(header_line_style),
        header_line_area,
    );
    frame.render_widget(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(header_line_style),
        header_bottom_line_area,
    );

    let scrollbar_area = layout[1].inner(Margin {
        vertical: 1,
        horizontal: 0,
    });
    let visible_row_count = usize::from(scrollbar_area.height.saturating_sub(1));
    if filtered_count > visible_row_count {
        let mut scrollbar_state = ScrollbarState::new(filtered_count)
            .position(selected_row.unwrap_or(table_state.offset()))
            .viewport_content_length(visible_row_count.max(1));
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .track_style(Style::default().fg(palette.muted))
            .thumb_style(Style::default().fg(palette.border))
            .begin_symbol(None)
            .end_symbol(None);
        frame.render_stateful_widget(scrollbar, scrollbar_area, &mut scrollbar_state);
    }

    let help = Paragraph::new(
        format!(
            " Ctrl+a: {}   Ctrl+e: {}   Ctrl+d: {}   Ctrl+f: {}   Ctrl+t: {}   Ctrl+o: {}   Enter: {}   ↑/↓: {}   Ctrl+q: {}",
            tr(app.language, "nueva", "new"),
            tr(app.language, "editar", "edit"),
            tr(app.language, "eliminar", "delete"),
            tr(app.language, "buscar", "search"),
            tr(app.language, "tema", "theme"),
            tr(app.language, "opciones", "settings"),
            tr(app.language, "conectar", "connect"),
            tr(app.language, "seleccionar", "select"),
            tr(app.language, "salir", "quit"),
        ),
    )
    .style(
        Style::default()
            .bg(palette.background)
            .fg(palette.muted),
    );
    frame.render_widget(help, layout[2]);
    let version =
        Paragraph::new("v1.0.0").style(Style::default().bg(palette.background).fg(palette.muted));
    let version_area = ratatui::layout::Rect {
        x: layout[2].right().saturating_sub(8),
        width: 8.min(layout[2].width),
        ..layout[2]
    };
    frame.render_widget(version, version_area);
}

fn render_theme_selection(frame: &mut Frame, app: &App, selected: crate::theme::Theme) {
    let palette = app.theme.palette();
    let area = centered_rect(45, 35, frame.area());
    frame.render_widget(Clear, area);

    let lines: Vec<Line> = crate::theme::Theme::ALL
        .iter()
        .map(|theme| {
            let style = if *theme == selected {
                Style::default()
                    .fg(palette.selected_foreground)
                    .bg(palette.selected_background)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(palette.foreground)
            };
            Line::from(Span::styled(format!(" {} ", theme.label()), style))
        })
        .collect();
    let dialog = Paragraph::new(lines)
        .block(
            Block::default()
                .title(tr(app.language, " Seleccionar tema ", " Select theme "))
                .borders(Borders::ALL)
                .border_type(border_type(app.rounded_corners))
                .border_style(Style::default().fg(palette.border)),
        )
        .style(
            Style::default()
                .fg(palette.foreground)
                .bg(palette.background),
        );
    frame.render_widget(dialog, area);

    let help_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);
    frame.render_widget(
        Paragraph::new(tr(
            app.language,
            " ↑/↓: seleccionar   Enter: aplicar   Esc: cancelar ",
            " ↑/↓: select   Enter: apply   Esc: cancel ",
        ))
        .style(Style::default().fg(palette.muted).bg(palette.background)),
        help_area[1],
    );
}

fn render_settings(
    frame: &mut Frame,
    app: &App,
    selected_option: usize,
    language: crate::config::Language,
    connection_target: crate::config::ConnectionTarget,
    sort_by_usage: bool,
    rounded_corners: bool,
) {
    let palette = app.theme.palette();
    let area = centered_rect(65, 40, frame.area());
    frame.render_widget(Clear, area);
    let dialog = Block::default()
        .title(tr(app.language, " Configuración ", " Settings "))
        .borders(Borders::ALL)
        .border_type(border_type(app.rounded_corners))
        .border_style(Style::default().fg(palette.border))
        .style(
            Style::default()
                .fg(palette.foreground)
                .bg(palette.background),
        );
    let content = dialog.inner(area);
    frame.render_widget(dialog, area);
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(35), Constraint::Percentage(65)])
        .split(content);

    let menu = Paragraph::new(Line::from(Span::styled(
        format!(
            " {} ",
            tr(app.language, "Opciones generales", "General options")
        ),
        Style::default()
            .fg(palette.selected_foreground)
            .bg(palette.selected_background)
            .add_modifier(Modifier::BOLD),
    )))
    .block(
        Block::default()
            .title(tr(app.language, " Menú ", " Menu "))
            .borders(Borders::RIGHT),
    )
    .style(
        Style::default()
            .fg(palette.foreground)
            .bg(palette.background),
    );
    frame.render_widget(menu, columns[0]);

    let labels = [
        tr(app.language, "Internacionalización", "Internationalization"),
        tr(app.language, "Destino de conexión", "Connection target"),
        tr(app.language, "Ordenar por uso", "Sort by usage"),
        tr(app.language, "Esquinas redondeadas", "Rounded corners"),
    ];
    let values = [
        match language {
            crate::config::Language::Spanish => "Español",
            crate::config::Language::English => "English",
        },
        match connection_target {
            crate::config::ConnectionTarget::SameTerminal => tr(
                app.language,
                "Nueva pestaña del mismo terminal",
                "New tab in the same terminal",
            ),
            crate::config::ConnectionTarget::NewWindow => {
                tr(app.language, "Nueva ventana", "New window")
            }
        },
        tr(
            app.language,
            if sort_by_usage {
                "Activado"
            } else {
                "Desactivado"
            },
            if sort_by_usage { "Enabled" } else { "Disabled" },
        ),
        tr(
            app.language,
            if rounded_corners {
                "Activadas"
            } else {
                "Desactivadas"
            },
            if rounded_corners {
                "Enabled"
            } else {
                "Disabled"
            },
        ),
    ];
    let lines: Vec<Line> = labels
        .iter()
        .zip(values)
        .enumerate()
        .map(|(index, (label, value))| {
            let style = if index == selected_option {
                Style::default()
                    .fg(palette.selected_foreground)
                    .bg(palette.selected_background)
            } else {
                Style::default().fg(palette.foreground)
            };
            Line::from(vec![
                Span::raw(format!(" {label}: ")),
                Span::styled(value.to_string(), style),
            ])
        })
        .collect();
    let details = Paragraph::new(lines)
        .block(
            Block::default()
                .title(tr(app.language, " Detalle ", " Details "))
                .borders(Borders::NONE),
        )
        .style(
            Style::default()
                .fg(palette.foreground)
                .bg(palette.background),
        );
    frame.render_widget(details, columns[1]);

    let help_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);
    frame.render_widget(
        Paragraph::new(tr(
            app.language,
            " ↑/↓: opción   ←/→: cambiar   Enter: guardar   Esc: cancelar ",
            " ↑/↓: option   ←/→: change   Enter: save   Esc: cancel ",
        ))
        .style(Style::default().fg(palette.muted).bg(palette.background)),
        help_area[1],
    );
}

fn render_form(
    frame: &mut Frame,
    app: &App,
    editing: bool,
    draft: &crate::app::Draft,
    field: usize,
    error: Option<&str>,
) {
    let palette = app.theme.palette();
    let area = centered_rect(60, 18, frame.area());
    frame.render_widget(Clear, area);
    let dialog_style = Style::default()
        .fg(palette.foreground)
        .bg(palette.background);
    frame.render_widget(Block::default().style(dialog_style), area);

    let labels = [
        tr(app.language, "Nombre", "Name"),
        "Host",
        tr(app.language, "Usuario", "User"),
        tr(app.language, "Puerto", "Port"),
        tr(app.language, "Archivo de identidad", "Identity file"),
        tr(app.language, "Descripción", "Description"),
    ];
    let values = [
        &draft.name,
        &draft.host,
        &draft.user,
        &draft.port,
        &draft.identity_file,
        &draft.description,
    ];
    let lines: Vec<Line> = labels
        .iter()
        .zip(values)
        .enumerate()
        .map(|(index, (label, value))| {
            let style = if index == field {
                Style::default()
                    .fg(palette.selected_foreground)
                    .bg(palette.selected_background)
            } else {
                Style::default().fg(palette.foreground)
            };
            Line::from(vec![
                Span::raw(format!("{label:>20}: ")),
                Span::styled(format!("{value} "), style),
            ])
        })
        .collect();
    let title = if editing {
        tr(app.language, " Editar sesión ", " Edit session ")
    } else {
        tr(app.language, " Nueva sesión ", " New session ")
    };
    let mut content = lines;
    if let Some(error) = error {
        content.push(Line::from(Span::styled(
            format!("{}: {error}", tr(app.language, "Error", "Error")),
            Style::default().fg(palette.error),
        )));
    }

    let form = Paragraph::new(content)
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_type(border_type(app.rounded_corners))
                .border_style(Style::default().fg(palette.border))
                .title_style(Style::default().fg(palette.header))
                .style(dialog_style),
        )
        .style(dialog_style);
    frame.render_widget(form, area);

    let help_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);
    frame.render_widget(
        Paragraph::new(tr(
            app.language,
            " Tab/↑/↓: campo   Enter: guardar   Esc: cancelar ",
            " Tab/↑/↓: field   Enter: save   Esc: cancel ",
        ))
        .style(Style::default().fg(palette.muted).bg(palette.background)),
        help_area[1],
    );
}

fn usage_cell(count: u64, maximum: u64, heat_color: Color) -> Cell<'static> {
    const BAR_WIDTH: usize = 8;
    let filled = count
        .saturating_mul(BAR_WIDTH as u64)
        .checked_div(maximum)
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or_default();
    let filled = if count == 0 { 0 } else { filled.max(1) };
    let bar = format!(
        "[{}{}] {count}",
        "#".repeat(filled.min(BAR_WIDTH)),
        "-".repeat(BAR_WIDTH.saturating_sub(filled))
    );
    Cell::from(Line::from(Span::styled(
        bar,
        Style::default().fg(if count == 0 {
            Color::DarkGray
        } else {
            heat_color
        }),
    )))
}

fn tr<'a>(language: crate::config::Language, spanish: &'a str, english: &'a str) -> &'a str {
    match language {
        crate::config::Language::Spanish => spanish,
        crate::config::Language::English => english,
    }
}

fn border_type(rounded_corners: bool) -> BorderType {
    if rounded_corners {
        BorderType::Rounded
    } else {
        BorderType::Plain
    }
}

fn render_delete_confirmation(frame: &mut Frame, app: &App) {
    let palette = app.theme.palette();
    let area = centered_rect(45, 6, frame.area());
    frame.render_widget(Clear, area);
    let name = &app.sessions[app.selected].name;
    let dialog = Paragraph::new(vec![Line::from(format!(
        "{} \"{name}\"?",
        tr(app.language, "¿Eliminar", "Delete"),
    ))])
    .block(
        Block::default()
            .title(tr(
                app.language,
                " Confirmar eliminación ",
                " Confirm deletion ",
            ))
            .borders(Borders::ALL)
            .border_type(border_type(app.rounded_corners))
            .border_style(Style::default().fg(palette.error)),
    )
    .style(
        Style::default()
            .fg(palette.foreground)
            .bg(palette.background),
    );
    frame.render_widget(dialog, area);

    let help_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);
    frame.render_widget(
        Paragraph::new(tr(
            app.language,
            " Enter/y: confirmar   n/Esc: cancelar ",
            " Enter/y: confirm   n/Esc: cancel ",
        ))
        .style(Style::default().fg(palette.muted).bg(palette.background)),
        help_area[1],
    );
}

fn render_confirmation(frame: &mut Frame, app: &App, title: &str, message: &str) {
    let palette = app.theme.palette();
    let area = centered_rect(45, 7, frame.area());
    frame.render_widget(Clear, area);
    let dialog = Paragraph::new(vec![
        Line::from(message.to_owned()),
        Line::from(Span::styled(
            "----------------------------------------",
            Style::default().fg(palette.muted),
        )),
    ])
    .block(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_type(border_type(app.rounded_corners))
            .border_style(Style::default().fg(palette.border)),
    )
    .style(
        Style::default()
            .fg(palette.foreground)
            .bg(palette.background),
    );
    frame.render_widget(dialog, area);
    let help_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);
    frame.render_widget(
        Paragraph::new(tr(
            app.language,
            " Enter/y: confirmar   n/Esc: cancelar ",
            " Enter/y: confirm   n/Esc: cancel ",
        ))
        .style(Style::default().fg(palette.muted).bg(palette.background)),
        help_area[1],
    );
}

fn centered_rect(width: u16, height: u16, area: ratatui::layout::Rect) -> ratatui::layout::Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - height) / 2),
            Constraint::Percentage(height),
            Constraint::Percentage((100 - height) / 2),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - width) / 2),
            Constraint::Percentage(width),
            Constraint::Percentage((100 - width) / 2),
        ])
        .split(vertical[1])[1]
}
