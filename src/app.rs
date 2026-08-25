use crossterm::event::KeyCode;

use crate::config::{ConnectionTarget, Language, Session, validate_session};
use crate::theme::Theme;

pub struct App {
    pub sessions: Vec<Session>,
    pub selected: usize,
    pub screen: Screen,
    pub theme: Theme,
    pub language: Language,
    pub connection_target: ConnectionTarget,
    pub sort_by_usage: bool,
    pub rounded_corners: bool,
    pub filter: String,
    pub filter_active: bool,
    pub filter_error: Option<String>,
}

pub enum Action {
    None,
    Quit,
    Connect(usize),
    Persist,
}

pub enum Screen {
    List,
    Form {
        editing: Option<usize>,
        draft: Draft,
        field: usize,
        error: Option<String>,
    },
    ConfirmDelete,
    ConfirmQuit,
    ConfirmConnect {
        index: usize,
    },
    ThemeSelect {
        selected: Theme,
    },
    Settings {
        selected_option: usize,
        language: Language,
        connection_target: ConnectionTarget,
        sort_by_usage: bool,
        rounded_corners: bool,
    },
}

pub struct Draft {
    pub name: String,
    pub host: String,
    pub user: String,
    pub port: String,
    pub identity_file: String,
    pub description: String,
}

impl Draft {
    fn empty() -> Self {
        Self {
            name: String::new(),
            host: String::new(),
            user: String::new(),
            port: "22".to_owned(),
            identity_file: String::new(),
            description: String::new(),
        }
    }

    fn from_session(session: &Session) -> Self {
        Self {
            name: session.name.clone(),
            host: session.host.clone(),
            user: session.user.clone(),
            port: session.port.to_string(),
            identity_file: session.identity_file.clone().unwrap_or_default(),
            description: session.description.clone(),
        }
    }

    fn to_session(&self) -> Result<Session, String> {
        let port = self
            .port
            .parse()
            .map_err(|_| "El puerto debe ser un numero entre 1 y 65535".to_owned())?;
        let session = Session {
            name: self.name.clone(),
            host: self.host.clone(),
            user: self.user.clone(),
            port,
            identity_file: (!self.identity_file.trim().is_empty())
                .then(|| self.identity_file.clone()),
            description: self.description.trim().to_owned(),
            usage_count: 0,
        };
        validate_session(&session).map_err(|error| error.to_string())?;
        Ok(session)
    }

    fn value_mut(&mut self, field: usize) -> &mut String {
        match field {
            0 => &mut self.name,
            1 => &mut self.host,
            2 => &mut self.user,
            3 => &mut self.port,
            4 => &mut self.identity_file,
            _ => &mut self.description,
        }
    }
}

impl App {
    pub fn new(
        sessions: Vec<Session>,
        theme: Theme,
        language: Language,
        connection_target: ConnectionTarget,
        sort_by_usage: bool,
        rounded_corners: bool,
    ) -> Self {
        Self {
            sessions,
            selected: 0,
            screen: Screen::List,
            theme,
            language,
            connection_target,
            sort_by_usage,
            rounded_corners,
            filter: String::new(),
            filter_active: false,
            filter_error: None,
        }
    }

    #[cfg(test)]
    pub fn handle_key(&mut self, code: KeyCode) -> Action {
        self.handle_key_with_modifiers(code, false)
    }

    pub fn handle_key_with_modifiers(&mut self, code: KeyCode, control: bool) -> Action {
        if control && code == KeyCode::Char('q') && matches!(self.screen, Screen::List) {
            self.screen = Screen::ConfirmQuit;
            return Action::None;
        }

        match &mut self.screen {
            Screen::List if self.filter_active => self.handle_filter_key(code, control),
            Screen::List => self.handle_list_key(code, control),
            Screen::Form { .. } => self.handle_form_key(code),
            Screen::ConfirmDelete => self.handle_delete_key(code),
            Screen::ConfirmQuit => self.handle_quit_key(code),
            Screen::ConfirmConnect { .. } => self.handle_connect_key(code),
            Screen::ThemeSelect { .. } => self.handle_theme_key(code),
            Screen::Settings { .. } => self.handle_settings_key(code),
        }
    }

    fn handle_list_key(&mut self, code: KeyCode, control: bool) -> Action {
        match code {
            KeyCode::Char('f') if control => {
                self.filter.clear();
                self.filter_error = None;
                self.filter_active = true;
                Action::None
            }
            KeyCode::Char('a') if control => {
                self.screen = Screen::Form {
                    editing: None,
                    draft: Draft::empty(),
                    field: 0,
                    error: None,
                };
                Action::None
            }
            KeyCode::Char('e') if control && !self.filtered_session_indices().is_empty() => {
                self.screen = Screen::Form {
                    editing: Some(self.selected),
                    draft: Draft::from_session(&self.sessions[self.selected]),
                    field: 0,
                    error: None,
                };
                Action::None
            }
            KeyCode::Char('d') if control && !self.filtered_session_indices().is_empty() => {
                self.screen = Screen::ConfirmDelete;
                Action::None
            }
            KeyCode::Char('t') if control => {
                self.screen = Screen::ThemeSelect {
                    selected: self.theme,
                };
                Action::None
            }
            KeyCode::Char('o') if control => {
                self.screen = Screen::Settings {
                    selected_option: 0,
                    language: self.language,
                    connection_target: self.connection_target,
                    sort_by_usage: self.sort_by_usage,
                    rounded_corners: self.rounded_corners,
                };
                Action::None
            }
            KeyCode::Up | KeyCode::Char('k') if !self.filtered_session_indices().is_empty() => {
                self.select_previous_filtered();
                Action::None
            }
            KeyCode::Down | KeyCode::Char('j') if !self.filtered_session_indices().is_empty() => {
                self.select_next_filtered();
                Action::None
            }
            KeyCode::Enter if !self.filtered_session_indices().is_empty() => {
                self.screen = Screen::ConfirmConnect {
                    index: self.selected,
                };
                Action::None
            }
            _ => Action::None,
        }
    }

    fn handle_filter_key(&mut self, code: KeyCode, control: bool) -> Action {
        match code {
            KeyCode::Esc => {
                self.filter.clear();
                self.filter_error = None;
                self.filter_active = false;
                self.ensure_selected_visible();
            }
            KeyCode::Enter => {
                self.filter_active = false;
                self.ensure_selected_visible();
            }
            KeyCode::Backspace => {
                self.filter.pop();
                self.update_filter_error();
                self.ensure_selected_visible();
            }
            KeyCode::Char(character) if !control => {
                self.filter.push(character);
                self.update_filter_error();
                self.ensure_selected_visible();
            }
            _ => {}
        }
        Action::None
    }

    pub fn filtered_session_indices(&self) -> Vec<usize> {
        let mut indices: Vec<usize> = self
            .sessions
            .iter()
            .enumerate()
            .filter_map(|(index, session)| self.session_matches_filter(session).then_some(index))
            .collect();
        if self.sort_by_usage {
            indices.sort_by_key(|index| std::cmp::Reverse(self.sessions[*index].usage_count));
        }
        indices
    }

    fn session_matches_filter(&self, session: &Session) -> bool {
        let filter = self.filter.trim();
        if filter.is_empty() || filter == "/" {
            return true;
        }

        if let Some(query) = filter.strip_prefix('/') {
            let mut parts = query.splitn(2, char::is_whitespace);
            let column = parts.next().unwrap_or_default();
            let value = parts.next().unwrap_or_default().trim();
            if value.is_empty() || !is_filter_column(column) {
                return true;
            }
            return match column.to_lowercase().as_str() {
                "nombre" | "name" => contains_ignore_case(&session.name, value),
                "host" => contains_ignore_case(&session.host, value),
                "usuario" | "user" => contains_ignore_case(&session.user, value),
                "puerto" | "port" => contains_ignore_case(&session.port.to_string(), value),
                "identidad" | "identity" | "identity_file" => contains_ignore_case(
                    session.identity_file.as_deref().unwrap_or_default(),
                    value,
                ),
                "descripcion" | "description" => contains_ignore_case(&session.description, value),
                _ => false,
            };
        }

        [
            &session.name,
            &session.host,
            &session.user,
            &session.port.to_string(),
            session.identity_file.as_deref().unwrap_or_default(),
            &session.description,
        ]
        .iter()
        .any(|value| contains_ignore_case(value, filter))
    }

    fn select_previous_filtered(&mut self) {
        let visible = self.filtered_session_indices();
        let position = visible
            .iter()
            .position(|index| *index == self.selected)
            .unwrap_or(0);
        self.selected = visible[position.checked_sub(1).unwrap_or(visible.len() - 1)];
    }

    fn select_next_filtered(&mut self) {
        let visible = self.filtered_session_indices();
        let position = visible
            .iter()
            .position(|index| *index == self.selected)
            .unwrap_or(0);
        self.selected = visible[(position + 1) % visible.len()];
    }

    fn ensure_selected_visible(&mut self) {
        let visible = self.filtered_session_indices();
        if let Some(index) = visible.first()
            && !visible.contains(&self.selected)
        {
            self.selected = *index;
        }
    }

    fn update_filter_error(&mut self) {
        self.filter_error = self.filter.strip_prefix('/').and_then(|filter| {
            let column = filter.split_whitespace().next().unwrap_or_default();
            if column.is_empty()
                || is_filter_column(column)
                || FILTER_COLUMNS
                    .iter()
                    .any(|known| known.starts_with(&column.to_lowercase()))
            {
                None
            } else {
                Some(format!("La columna '{column}' no existe"))
            }
        });
    }

    fn handle_form_key(&mut self, code: KeyCode) -> Action {
        let (editing, draft, field, error) = match &mut self.screen {
            Screen::Form {
                editing,
                draft,
                field,
                error,
            } => (editing, draft, field, error),
            _ => unreachable!(),
        };

        match code {
            KeyCode::Esc => {
                self.screen = Screen::List;
                Action::None
            }

            KeyCode::Tab | KeyCode::Down => {
                *field = (*field + 1) % 6;
                *error = None;
                Action::None
            }
            KeyCode::BackTab | KeyCode::Up => {
                *field = field.checked_sub(1).unwrap_or(5);
                *error = None;
                Action::None
            }
            KeyCode::Backspace => {
                draft.value_mut(*field).pop();
                *error = None;
                Action::None
            }
            KeyCode::Char(character) => {
                draft.value_mut(*field).push(character);
                *error = None;
                Action::None
            }
            KeyCode::Enter => match draft.to_session() {
                Ok(mut session) => {
                    if self.sessions.iter().enumerate().any(|(index, existing)| {
                        Some(index) != *editing
                            && existing
                                .name
                                .trim()
                                .eq_ignore_ascii_case(session.name.trim())
                    }) {
                        *error = Some(format!(
                            "Ya existe una sesión con el nombre '{}'",
                            session.name.trim()
                        ));
                        return Action::None;
                    }
                    if let Some(index) = editing {
                        session.usage_count = self.sessions[*index].usage_count;
                        self.sessions[*index] = session;
                        self.selected = *index;
                    } else {
                        self.sessions.push(session);
                        self.selected = self.sessions.len() - 1;
                    }
                    self.screen = Screen::List;
                    Action::Persist
                }
                Err(message) => {
                    *error = Some(message);
                    Action::None
                }
            },
            _ => Action::None,
        }
    }

    fn handle_delete_key(&mut self, code: KeyCode) -> Action {
        match code {
            KeyCode::Char('y') | KeyCode::Enter => {
                self.sessions.remove(self.selected);
                if self.selected >= self.sessions.len() && !self.sessions.is_empty() {
                    self.selected = self.sessions.len() - 1;
                }

                self.screen = Screen::List;
                Action::Persist
            }
            KeyCode::Char('n') | KeyCode::Esc => {
                self.screen = Screen::List;
                Action::None
            }
            _ => Action::None,
        }
    }

    fn handle_quit_key(&mut self, code: KeyCode) -> Action {
        match code {
            KeyCode::Char('y') | KeyCode::Enter => Action::Quit,
            KeyCode::Char('n') | KeyCode::Esc => {
                self.screen = Screen::List;
                Action::None
            }
            _ => Action::None,
        }
    }

    fn handle_connect_key(&mut self, code: KeyCode) -> Action {
        match code {
            KeyCode::Char('y') | KeyCode::Enter => {
                let index = match self.screen {
                    Screen::ConfirmConnect { index } => index,
                    _ => unreachable!(),
                };
                self.screen = Screen::List;
                Action::Connect(index)
            }
            KeyCode::Char('n') | KeyCode::Esc => {
                self.screen = Screen::List;
                Action::None
            }
            _ => Action::None,
        }
    }

    fn handle_theme_key(&mut self, code: KeyCode) -> Action {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.screen = Screen::List;
                Action::None
            }

            KeyCode::Up | KeyCode::Char('k') => {
                if let Screen::ThemeSelect { selected } = &mut self.screen {
                    *selected = selected.previous();
                }
                Action::None
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if let Screen::ThemeSelect { selected } = &mut self.screen {
                    *selected = selected.next();
                }
                Action::None
            }
            KeyCode::Enter => {
                let selected = match self.screen {
                    Screen::ThemeSelect { selected } => selected,
                    _ => unreachable!(),
                };
                self.theme = selected;
                self.screen = Screen::List;
                Action::Persist
            }
            _ => Action::None,
        }
    }

    fn handle_settings_key(&mut self, code: KeyCode) -> Action {
        let (selected_option, language, connection_target, sort_by_usage, rounded_corners) =
            match &mut self.screen {
                Screen::Settings {
                    selected_option,
                    language,
                    connection_target,
                    sort_by_usage,
                    rounded_corners,
                } => (
                    selected_option,
                    language,
                    connection_target,
                    sort_by_usage,
                    rounded_corners,
                ),
                _ => unreachable!(),
            };

        match code {
            KeyCode::Esc => {
                self.screen = Screen::List;
                Action::None
            }
            KeyCode::Up | KeyCode::Char('k') => {
                *selected_option = selected_option.checked_sub(1).unwrap_or(3);
                Action::None
            }
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                *selected_option = (*selected_option + 1) % 4;
                Action::None
            }
            KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') => {
                if *selected_option == 0 {
                    *language = language.next();
                } else if *selected_option == 1 {
                    *connection_target = connection_target.next();
                } else if *selected_option == 2 {
                    *sort_by_usage = !*sort_by_usage;
                } else {
                    *rounded_corners = !*rounded_corners;
                }
                Action::None
            }
            KeyCode::Enter => {
                let (language, connection_target, sort_by_usage, rounded_corners) =
                    match self.screen {
                        Screen::Settings {
                            language,
                            connection_target,
                            sort_by_usage,
                            rounded_corners,
                            ..
                        } => (language, connection_target, sort_by_usage, rounded_corners),
                        _ => unreachable!(),
                    };
                self.language = language;
                self.connection_target = connection_target;
                self.sort_by_usage = sort_by_usage;
                self.rounded_corners = rounded_corners;
                self.screen = Screen::List;
                Action::Persist
            }
            _ => Action::None,
        }
    }

    pub fn record_connection(&mut self, index: usize) {
        self.sessions[index].usage_count = self.sessions[index].usage_count.saturating_add(1);
    }
}

fn contains_ignore_case(value: &str, query: &str) -> bool {
    value.to_lowercase().contains(&query.to_lowercase())
}

const FILTER_COLUMNS: [&str; 12] = [
    "nombre",
    "name",
    "host",
    "usuario",
    "user",
    "puerto",
    "port",
    "identidad",
    "identity",
    "identity_file",
    "descripcion",
    "description",
];

fn is_filter_column(column: &str) -> bool {
    matches!(
        column.to_lowercase().as_str(),
        "nombre"
            | "name"
            | "host"
            | "usuario"
            | "user"
            | "puerto"
            | "port"
            | "identidad"
            | "identity"
            | "identity_file"
            | "descripcion"
            | "description"
    )
}

#[cfg(test)]
mod tests {
    use crossterm::event::KeyCode;

    use crate::{
        config::{ConnectionTarget, Language},
        theme::Theme,
    };

    use super::{Action, App, Screen};
    use crate::config::Session;

    #[test]
    fn creates_a_session_from_the_form() {
        let mut app = test_app(Vec::new());
        app.handle_key_with_modifiers(KeyCode::Char('a'), true);
        for character in "Local".chars() {
            app.handle_key(KeyCode::Char(character));
        }
        app.handle_key(KeyCode::Tab);
        for character in "localhost".chars() {
            app.handle_key(KeyCode::Char(character));
        }
        app.handle_key(KeyCode::Tab);
        for character in "admin".chars() {
            app.handle_key(KeyCode::Char(character));
        }

        assert!(matches!(app.handle_key(KeyCode::Enter), Action::Persist));
        assert_eq!(app.sessions.len(), 1);
        assert!(matches!(app.screen, Screen::List));
    }

    #[test]
    fn selects_and_persists_the_theme() {
        let mut app = test_app(Vec::new());

        assert!(matches!(
            app.handle_key_with_modifiers(KeyCode::Char('t'), true),
            Action::None
        ));
        assert!(matches!(app.screen, Screen::ThemeSelect { .. }));
        app.handle_key(KeyCode::Down);
        assert!(matches!(app.handle_key(KeyCode::Enter), Action::Persist));
        assert_eq!(app.theme, Theme::Monokai);
    }

    #[test]
    fn moves_up_to_the_previous_theme() {
        let mut app = App::new(
            Vec::new(),
            Theme::Monokai,
            Language::Spanish,
            ConnectionTarget::SameTerminal,
            false,
            true,
        );
        app.handle_key_with_modifiers(KeyCode::Char('t'), true);

        app.handle_key(KeyCode::Up);
        assert!(matches!(
            app.screen,
            Screen::ThemeSelect {
                selected: Theme::TokioNight
            }
        ));
    }

    #[test]
    fn rejects_a_duplicate_session_name() {
        let mut app = App::new(
            vec![Session {
                name: "Produccion".to_owned(),
                host: "server.example.com".to_owned(),
                user: "deploy".to_owned(),
                port: 22,
                identity_file: None,
                description: String::new(),
                usage_count: 0,
            }],
            Theme::TokioNight,
            Language::Spanish,
            ConnectionTarget::SameTerminal,
            false,
            true,
        );
        app.handle_key_with_modifiers(KeyCode::Char('a'), true);
        for character in "produccion".chars() {
            app.handle_key(KeyCode::Char(character));
        }
        app.handle_key(KeyCode::Tab);
        for character in "other.example.com".chars() {
            app.handle_key(KeyCode::Char(character));
        }
        app.handle_key(KeyCode::Tab);
        app.handle_key(KeyCode::Char('u'));

        assert!(matches!(app.handle_key(KeyCode::Enter), Action::None));
        assert_eq!(app.sessions.len(), 1);
        assert!(matches!(app.screen, Screen::Form { .. }));
    }

    #[test]
    fn filters_by_any_column_and_a_specific_column() {
        let sessions = vec![
            Session {
                name: "Produccion".to_owned(),
                host: "prod.example.com".to_owned(),
                user: "deploy".to_owned(),
                port: 22,
                identity_file: None,
                description: String::new(),
                usage_count: 0,
            },
            Session {
                name: "Desarrollo".to_owned(),
                host: "dev.example.com".to_owned(),
                user: "developer".to_owned(),
                port: 2200,
                identity_file: None,
                description: String::new(),
                usage_count: 0,
            },
        ];
        let mut app = test_app(sessions);

        app.filter = "2200".to_owned();
        assert_eq!(app.filtered_session_indices(), vec![1]);
        app.filter = "/usuario deploy".to_owned();
        assert_eq!(app.filtered_session_indices(), vec![0]);
    }

    #[test]
    fn shows_an_error_for_an_unknown_filter_column_without_filtering() {
        let mut app = App::new(
            vec![Session {
                name: "Produccion".to_owned(),
                host: "prod.example.com".to_owned(),
                user: "deploy".to_owned(),
                port: 22,
                identity_file: None,
                description: String::new(),
                usage_count: 0,
            }],
            Theme::TokioNight,
            Language::Spanish,
            ConnectionTarget::SameTerminal,
            false,
            true,
        );

        app.handle_key_with_modifiers(KeyCode::Char('f'), true);
        for character in "/servidor prod".chars() {
            app.handle_key(KeyCode::Char(character));
        }

        assert_eq!(app.filtered_session_indices(), vec![0]);
        assert_eq!(
            app.filter_error.as_deref(),
            Some("La columna 'servidor' no existe")
        );
    }

    #[test]
    fn saves_settings_and_increments_session_usage() {
        let mut app = test_app(vec![Session {
            name: "Produccion".to_owned(),
            host: "server.example.com".to_owned(),
            user: "deploy".to_owned(),
            port: 22,
            identity_file: None,
            description: String::new(),
            usage_count: 0,
        }]);

        app.handle_key_with_modifiers(KeyCode::Char('o'), true);
        app.handle_key(KeyCode::Right);
        app.handle_key(KeyCode::Down);
        app.handle_key(KeyCode::Right);
        assert!(matches!(app.handle_key(KeyCode::Enter), Action::Persist));
        assert_eq!(app.language, Language::English);
        assert_eq!(app.connection_target, ConnectionTarget::NewWindow);

        app.record_connection(0);
        assert_eq!(app.sessions[0].usage_count, 1);
    }

    #[test]
    fn sorts_filtered_sessions_by_usage_when_enabled() {
        let mut app = test_app(vec![
            Session {
                name: "Menos usada".to_owned(),
                host: "one.example.com".to_owned(),
                user: "deploy".to_owned(),
                port: 22,
                identity_file: None,
                description: String::new(),
                usage_count: 1,
            },
            Session {
                name: "Más usada".to_owned(),
                host: "two.example.com".to_owned(),
                user: "deploy".to_owned(),
                port: 22,
                identity_file: None,
                description: String::new(),
                usage_count: 5,
            },
        ]);
        app.sort_by_usage = true;

        assert_eq!(app.filtered_session_indices(), vec![1, 0]);
    }

    fn test_app(sessions: Vec<Session>) -> App {
        App::new(
            sessions,
            Theme::TokioNight,
            Language::Spanish,
            ConnectionTarget::SameTerminal,
            false,
            true,
        )
    }
}
