# Plan técnico

## Datos

Las sesiones, el tema y la configuración general viven en `~/.config/ssh-tui/sessions.toml` (o el directorio de configuración equivalente de Windows). Cada sesión almacena descripción y contador de uso; la configuración persiste `language`, `connection_target`, `sort_by_usage` y `rounded_corners`.

## Componentes

- `config`: deserializa TOML, valida las sesiones y persiste sus metadatos y las preferencias.
- `app`: conserva la selección, filtra sesiones por columnas con validación, incrementa el uso tras una conexión y coordina los diálogos de tema y configuración.
- `theme`: define las diez paletas disponibles y el orden del selector.
- `ui`: dibuja el panel principal, el uso y los diálogos de preferencias, y aplica la paleta activa a toda la interfaz.
- `ssh`: inicia sin bloquear `wt -w 0 new-tab --title <nombre> ssh ...` o `wt new-window --title <nombre> ssh ...`, según la preferencia.
- `main`: coordina el bucle de eventos de Crossterm y la limpieza de terminal.

## Pruebas

Probar el análisis de configuraciones válidas, la persistencia y el cambio de tema. La interacción de terminal y el binario `ssh` se verifican manualmente.
