# ssh-tui

Gestor de sesiones SSH para terminal construido con Rust, Ratatui y Crossterm.

## Uso

1. Ejecuta `cargo run`. Si aún no existe configuración, la aplicación abre una lista vacía.
2. Pulsa `a` para crear tu primera sesión. La aplicación crea el archivo en el directorio de configuración:
   - Windows: `%APPDATA%\ssh-tui\sessions.toml`
   - Linux: `~/.config/ssh-tui/sessions.toml`
   - macOS: `~/Library/Application Support/ssh-tui/sessions.toml`
3. También puedes partir de `sessions.example.toml`.

La tabla muestra nombre, host, usuario, puerto, identidad, descripción y una barra de uso. Usa `Ctrl+f` para buscar en todas las columnas, o `/columna filtro` para filtrar por `nombre`, `host`, `usuario`, `puerto`, `identidad` o `descripción`. El título del listado indica el total y la cantidad filtrada. Usa `Ctrl+a` para crear, `Ctrl+e` para editar, `Ctrl+d` para eliminar, `Ctrl+t` para abrir el selector de temas, `Ctrl+o` para abrir configuración, `Up`/`Down` o `j`/`k` para seleccionar, `Enter` para conectarte y `Ctrl+q` para salir. Los cambios se guardan inmediatamente.

Los temas disponibles son Tokio Night, Monokai, Dracula, Catppuccin Mocha, Gruvbox Dark, Nord, Solarized Dark, One Dark, GitHub Dark, Tokio Storm y Purple. La selección se almacena como `theme` en `sessions.toml`.

En **Ctrl+o > Opciones generales** puedes cambiar el idioma entre español e inglés, elegir si las conexiones se abren en una pestaña de la ventana actual o en una ventana nueva, activar el orden descendente por uso y alternar las esquinas redondeadas. El contador de uso aumenta cuando Windows Terminal inicia correctamente una conexión.

La aplicación nunca guarda contraseñas; OpenSSH gestiona la autenticación mediante claves, `ssh-agent` o su configuración existente.

En Windows, `Enter` requiere [Windows Terminal](https://aka.ms/terminal). El comando `wt -w 0` abre una pestaña titulada con el nombre de la sesión en la misma ventana de terminal. En Linux, la conexión se ejecuta con `ssh` en la misma terminal: la interfaz se oculta durante la conexión y se restaura al desconectarte.

## Licencia

Este proyecto se distribuye bajo la [licencia MIT](LICENSE).
