use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::theme::Theme;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Session {
    pub name: String,
    pub host: String,
    pub user: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity_file: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub usage_count: u64,
}

#[derive(Debug, Default, Deserialize, Serialize)]
pub struct Config {
    #[serde(default)]
    pub theme: Theme,
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub connection_target: ConnectionTarget,
    #[serde(default)]
    pub sort_by_usage: bool,
    #[serde(default = "default_rounded_corners")]
    pub rounded_corners: bool,
    #[serde(default)]
    pub sessions: Vec<Session>,
}

pub fn load() -> Result<Config> {
    let path = config_path()?;
    match fs::read_to_string(&path) {
        Ok(contents) => parse(&contents),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Config::default()),
        Err(error) => Err(error).with_context(|| format!("No se pudo leer {}", path.display())),
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    #[default]
    Spanish,
    English,
}

impl Language {
    pub fn next(self) -> Self {
        match self {
            Self::Spanish => Self::English,
            Self::English => Self::Spanish,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ConnectionTarget {
    #[default]
    SameTerminal,
    NewWindow,
}

impl ConnectionTarget {
    pub fn next(self) -> Self {
        match self {
            Self::SameTerminal => Self::NewWindow,
            Self::NewWindow => Self::SameTerminal,
        }
    }
}

pub fn save(
    sessions: &[Session],
    theme: Theme,
    language: Language,
    connection_target: ConnectionTarget,
    sort_by_usage: bool,
    rounded_corners: bool,
) -> Result<()> {
    let path = config_path()?;
    save_to_path(
        &path,
        sessions,
        theme,
        language,
        connection_target,
        sort_by_usage,
        rounded_corners,
    )
}

fn save_to_path(
    path: &Path,
    sessions: &[Session],
    theme: Theme,
    language: Language,
    connection_target: ConnectionTarget,
    sort_by_usage: bool,
    rounded_corners: bool,
) -> Result<()> {
    validate_sessions(sessions)?;

    let contents = toml::to_string_pretty(&Config {
        theme,
        language,
        connection_target,
        sort_by_usage,
        rounded_corners,
        sessions: sessions.to_vec(),
    })
    .context("No se pudo generar la configuración TOML")?;
    let parent = path
        .parent()
        .context("La ruta de configuración no es válida")?;
    fs::create_dir_all(parent).with_context(|| format!("No se pudo crear {}", parent.display()))?;
    fs::write(path, contents).with_context(|| format!("No se pudo guardar {}", path.display()))
}

pub fn config_path() -> Result<PathBuf> {
    let config_dir = dirs::config_dir().context("No se encontró el directorio de configuración")?;
    Ok(config_dir.join("ssh-tui").join("sessions.toml"))
}

pub fn parse(contents: &str) -> Result<Config> {
    let config: Config = toml::from_str(contents).context("El TOML no es válido")?;
    validate_sessions(&config.sessions)?;
    Ok(config)
}

pub fn validate_sessions(sessions: &[Session]) -> Result<()> {
    for (index, session) in sessions.iter().enumerate() {
        validate_session(session)?;
        if sessions[..index].iter().any(|previous| {
            previous
                .name
                .trim()
                .eq_ignore_ascii_case(session.name.trim())
        }) {
            bail!("El nombre de sesión '{}' ya existe", session.name.trim());
        }
    }
    Ok(())
}

pub fn validate_session(session: &Session) -> Result<()> {
    if session.name.trim().is_empty()
        || session.host.trim().is_empty()
        || session.user.trim().is_empty()
    {
        bail!("Cada sesión requiere nombre, host y usuario");
    }
    if session.port == 0 {
        bail!("El puerto SSH debe estar entre 1 y 65535");
    }
    Ok(())
}

fn default_port() -> u16 {
    22
}

fn is_zero(value: &u64) -> bool {
    *value == 0
}

fn default_rounded_corners() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::{
        config::{ConnectionTarget, Language},
        theme::Theme,
    };

    use super::{Session, parse, save_to_path};

    #[test]
    fn parses_a_valid_session_with_default_port() {
        let config = parse(
            r#"
            [[sessions]]
            name = "Produccion"
            host = "server.example.com"
            user = "deploy"
            "#,
        )
        .unwrap();

        assert_eq!(config.sessions.len(), 1);
        assert_eq!(config.sessions[0].port, 22);
    }

    #[test]
    fn accepts_an_empty_session_list() {
        assert!(parse("sessions = []").is_ok());
    }

    #[test]
    fn parses_the_selected_theme() {
        let config = parse("theme = \"monokai\"").unwrap();

        assert_eq!(config.theme, Theme::Monokai);
    }

    #[test]
    fn parses_extended_theme_names() {
        let config = parse("theme = \"github-dark\"").unwrap();

        assert_eq!(config.theme, Theme::GitHubDark);
    }

    #[test]
    fn parses_settings_and_session_metadata() {
        let config = parse(
            r#"
            language = "english"
            connection_target = "new-window"
            sort_by_usage = true

            [[sessions]]
            name = "Production"
            host = "server.example.com"
            user = "deploy"
            description = "Primary environment"
            usage_count = 4
            "#,
        )
        .unwrap();

        assert_eq!(config.language, Language::English);
        assert_eq!(config.connection_target, ConnectionTarget::NewWindow);
        assert!(config.sort_by_usage);
        assert_eq!(config.sessions[0].description, "Primary environment");
        assert_eq!(config.sessions[0].usage_count, 4);
    }

    #[test]
    fn rejects_duplicate_session_names() {
        let result = parse(
            r#"
            [[sessions]]
            name = "Produccion"
            host = "one.example.com"
            user = "deploy"

            [[sessions]]
            name = "produccion"
            host = "two.example.com"
            user = "deploy"
            "#,
        );

        assert!(result.is_err());
    }

    #[test]
    fn writes_valid_sessions_as_toml() {
        let path = std::env::temp_dir().join(format!("ssh-tui-test-{}.toml", std::process::id()));
        let sessions = [Session {
            name: "Local".to_owned(),
            host: "localhost".to_owned(),
            user: "admin".to_owned(),
            port: 22,
            identity_file: None,
            description: String::new(),
            usage_count: 0,
        }];

        save_to_path(
            &path,
            &sessions,
            Theme::TokioNight,
            Language::Spanish,
            ConnectionTarget::SameTerminal,
            false,
            true,
        )
        .unwrap();
        let saved = fs::read_to_string(&path).unwrap();
        fs::remove_file(path).unwrap();

        assert_eq!(parse(&saved).unwrap().sessions[0].name, "Local");
    }
}
