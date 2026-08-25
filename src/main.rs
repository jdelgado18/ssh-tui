mod app;
mod config;
mod ssh;
mod theme;
mod ui;

use std::{io::stdout, time::Duration};

use anyhow::{Context, Result};
use app::{Action, App};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

fn main() -> Result<()> {
    let config = config::load().context("No se pudieron cargar las sesiones SSH")?;
    run_ui(App::new(
        config.sessions,
        config.theme,
        config.language,
        config.connection_target,
        config.sort_by_usage,
        config.rounded_corners,
    ))
}

fn run_ui(mut app: App) -> Result<()> {
    enable_raw_mode().context("No se pudo habilitar el modo raw de la terminal")?;
    let mut output = stdout();
    execute!(output, EnterAlternateScreen, EnableMouseCapture)
        .context("No se pudo preparar la terminal")?;

    let mut terminal = Terminal::new(CrosstermBackend::new(output))
        .context("No se pudo inicializar la interfaz")?;
    let result = (|| -> Result<()> {
        loop {
            terminal.draw(|frame| ui::render(frame, &app))?;

            if event::poll(Duration::from_millis(100))?
                && let Event::Key(key) = event::read()?
            {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                match app.handle_key_with_modifiers(
                    key.code,
                    key.modifiers.contains(KeyModifiers::CONTROL),
                ) {
                    Action::Quit => return Ok(()),
                    Action::Connect(index) => {
                        suspend_ui(&mut terminal)?;
                        let connection = ssh::connect(&app.sessions[index], app.connection_target);
                        restore_ui(&mut terminal)?;
                        connection.context("No se pudo abrir la conexión SSH")?;
                        app.record_connection(index);
                        config::save(
                            &app.sessions,
                            app.theme,
                            app.language,
                            app.connection_target,
                            app.sort_by_usage,
                            app.rounded_corners,
                        )
                        .context("No se pudieron guardar las sesiones SSH")?;
                    }

                    Action::Persist => config::save(
                        &app.sessions,
                        app.theme,
                        app.language,
                        app.connection_target,
                        app.sort_by_usage,
                        app.rounded_corners,
                    )
                    .context("No se pudieron guardar las sesiones SSH")?,
                    Action::None => {}
                }
            }
        }
    })();

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    result
}

fn suspend_ui(terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        let _ = terminal;
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        disable_raw_mode().context("No se pudo deshabilitar el modo raw de la terminal")?;
        execute!(
            terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture
        )
        .context("No se pudo restaurar la terminal")?;
        terminal.show_cursor()?;
        Ok(())
    }
}

fn restore_ui(terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        let _ = terminal;
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        enable_raw_mode().context("No se pudo habilitar el modo raw de la terminal")?;
        execute!(
            terminal.backend_mut(),
            EnterAlternateScreen,
            EnableMouseCapture
        )
        .context("No se pudo preparar la terminal")?;
        terminal.clear()?;
        Ok(())
    }
}
