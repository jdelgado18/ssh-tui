use std::process::Command;

#[cfg(not(target_os = "windows"))]
use anyhow::bail;
use anyhow::{Context, Result};

use crate::config::{ConnectionTarget, Session};

pub fn connect(session: &Session, target: ConnectionTarget) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        Command::new("wt")
            .args(windows_terminal_arguments(session, target))
            .spawn()
            .with_context(|| {
                format!(
                    "No se pudo abrir Windows Terminal para la sesión {}. Instala Windows Terminal o asegúrate de que 'wt' esté disponible en PATH",
                    session.name
                )
            })?;
    }

    #[cfg(target_os = "linux")]
    {
        let _ = target;
        let status = Command::new("ssh")
            .args(ssh_arguments(session))
            .status()
            .with_context(|| format!("No se pudo ejecutar ssh para la sesión {}", session.name))?;
        if !status.success() {
            bail!("ssh finalizó con {status}");
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = target;
        let status = Command::new("ssh")
            .args(ssh_arguments(session))
            .status()
            .with_context(|| format!("No se pudo ejecutar ssh para la sesión {}", session.name))?;
        if !status.success() {
            bail!("ssh finalizó con {status}");
        }
    }

    Ok(())
}

fn ssh_arguments(session: &Session) -> Vec<String> {
    let mut arguments = vec!["-p".to_owned(), session.port.to_string()];

    if let Some(identity_file) = &session.identity_file {
        arguments.push("-i".to_owned());
        arguments.push(identity_file.clone());
    }

    arguments.push(format!("{}@{}", session.user, session.host));
    arguments
}

#[cfg(target_os = "windows")]
fn windows_terminal_arguments(session: &Session, target: ConnectionTarget) -> Vec<String> {
    let mut arguments = match target {
        ConnectionTarget::SameTerminal => {
            vec!["-w".to_owned(), "0".to_owned(), "new-tab".to_owned()]
        }
        ConnectionTarget::NewWindow => vec!["new-window".to_owned()],
    };
    arguments.extend(["--title".to_owned(), session.name.clone(), "ssh".to_owned()]);
    arguments.extend(ssh_arguments(session));
    arguments
}

#[cfg(test)]
mod tests {
    use super::ssh_arguments;
    #[cfg(target_os = "windows")]
    use super::windows_terminal_arguments;
    #[cfg(target_os = "windows")]
    use crate::config::ConnectionTarget;
    use crate::config::Session;

    fn session() -> Session {
        Session {
            name: "Produccion".to_owned(),
            host: "server.example.com".to_owned(),
            user: "deploy".to_owned(),
            port: 2222,
            identity_file: Some("C:\\Users\\me\\.ssh\\id_ed25519".to_owned()),
            description: String::new(),
            usage_count: 0,
        }
    }

    #[test]
    fn builds_ssh_arguments() {
        assert_eq!(
            ssh_arguments(&session()),
            [
                "-p",
                "2222",
                "-i",
                "C:\\Users\\me\\.ssh\\id_ed25519",
                "deploy@server.example.com",
            ]
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn builds_a_titled_terminal_tab_command() {
        assert_eq!(
            windows_terminal_arguments(&session(), ConnectionTarget::SameTerminal),
            [
                "-w",
                "0",
                "new-tab",
                "--title",
                "Produccion",
                "ssh",
                "-p",
                "2222",
                "-i",
                "C:\\Users\\me\\.ssh\\id_ed25519",
                "deploy@server.example.com",
            ]
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn builds_a_new_window_command() {
        assert_eq!(
            windows_terminal_arguments(&session(), ConnectionTarget::NewWindow)[..3],
            ["new-window", "--title", "Produccion"]
        );
    }
}
