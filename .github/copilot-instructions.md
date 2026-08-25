# ssh-tui Copilot Instructions

## Commands

- Run the application: `cargo run`
- Build: `cargo build`
- Run all tests: `cargo test --bin ssh-tui`
- Run one test: `cargo test --bin ssh-tui app::tests::creates_a_session_from_the_form`
- Check formatting: `cargo fmt --check`
- Run Rust lints: `cargo clippy --all-targets -- -D warnings`

## Architecture

- `src/main.rs` owns application startup and the event loop. It loads TOML configuration, constructs `App`, renders through `ui::render`, and executes the side effects requested by `Action` (`ssh::connect` and `config::save`).
- `src/app.rs` is the state machine. `App` owns sessions, theme, filtering, selection, and the current mode (`List`, `Form`, `ConfirmDelete`, or `ThemeSelect`). Keep keyboard handling and state transitions here; return an `Action` for side effects rather than performing I/O from the state machine.
- `src/config.rs` defines the persisted `Config`/`Session` model and reads/writes `sessions.toml` beneath the platform configuration directory (`ssh-tui`). Changes to session data or the selected theme must remain compatible with that TOML format and be persisted through `Action::Persist`.
- `src/ui.rs` renders the `App` state with Ratatui. Keep it presentation-only: rendering receives `&App` and does not mutate state.
- `src/theme.rs` maps serialized, kebab-case `ThemeName` values to palettes consumed by the UI.
- `src/ssh.rs` turns the selected session into a Windows Terminal (`wt -w 0 new-tab`) command that invokes `ssh`. The application deliberately delegates authentication to OpenSSH and never stores passwords.

## Repository Conventions

- User-facing text is Spanish, including labels, dialogs, errors, and README updates.
- Session names are trimmed and unique case-insensitively. Require `name`, `host`, and `user`; default an omitted port to `22`; normalize an empty identity-file field to `None`.
- Filtering accepts free-text searches across columns and column form `/column value`. Preserve the documented Spanish names (`nombre`, `host`, `usuario`, `puerto`, `identidad`) and supported English aliases (`name`, `user`, `port`, `identity`, `identity_file`) when extending it.
- Mutations to sessions and theme save immediately. Ensure every new mutation path returns `Action::Persist` after updating state.
- Theme names in TOML are kebab-case (for example, `tokio-night` and `github-dark`); add new themes through `ThemeName` and its palette mapping together.
- Keep connection-launch changes compatible with Windows Terminal tab behavior and construct SSH arguments as separate command arguments rather than a shell string.
