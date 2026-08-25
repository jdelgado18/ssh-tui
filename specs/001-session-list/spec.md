# Listado de sesiones SSH

## Objetivo

Como operador, quiero seleccionar una sesión SSH desde una interfaz de terminal para conectarme sin recordar sus detalles.

## Escenarios de aceptación

1. Dada una configuración válida con dos sesiones, al iniciar la aplicación se muestran ambas y queda seleccionada la primera.
2. Al pulsar `Down` o `j`, se selecciona la sesión siguiente; al pulsar `Up` o `k`, la anterior.
3. Al pulsar `Enter`, Windows Terminal abre una pestaña nueva en la misma ventana, titulada con el nombre de la sesión, que ejecuta `ssh` con el usuario, host, puerto y archivo de identidad elegidos; la interfaz sigue abierta.
4. Al pulsar `q` o `Esc`, la aplicación sale sin ejecutar SSH.
5. Si no existe o no es válida la configuración, la aplicación muestra un error descriptivo y no inicia la interfaz.
6. Al solicitar salir o conectar a una sesión, la aplicación muestra un diálogo de confirmación antes de continuar.

## Gestión de sesiones

1. Al pulsar `Ctrl+a`, el usuario puede crear una sesión proporcionando nombre, host, usuario, puerto, archivo de identidad opcional y descripción.
2. Al pulsar `Ctrl+e`, puede modificar la sesión seleccionada.
3. Al pulsar `Ctrl+d`, debe confirmar antes de eliminar la sesión seleccionada.
4. Cada creación, edición o eliminación se guarda inmediatamente en `sessions.toml`.
5. La lista puede quedar vacía para que un usuario cree su primera sesión.
6. Si los datos de una sesión no son válidos, el formulario muestra el motivo y no guarda cambios.
7. El nombre de sesión es único sin distinguir mayúsculas y minúsculas; al crear o editar, un nombre repetido muestra un error y no guarda cambios.
8. Al iniciar correctamente una conexión, el contador de uso de esa sesión aumenta y se persiste.

## Presentación y temas

1. El listado muestra una tabla con las columnas de orden, nombre, host, usuario, puerto, archivo de identidad, descripción y uso.
2. El encabezado de la tabla incluye líneas superior e inferior para separarlo del título y las filas.
3. La fila seleccionada se diferencia visualmente del resto de la tabla.
4. El listado muestra una barra de desplazamiento vertical sincronizada con la selección solo cuando hay más filas que espacio visible.
5. La interfaz tiene un único panel principal titulado `Sesiones SSH - [Tema]`, que contiene los paneles de filtrado y listado.
6. Al pulsar `Ctrl+t`, la aplicación muestra un diálogo de selección con Tokio Night, Monokai, Dracula, Catppuccin Mocha, Gruvbox Dark, Nord, Solarized Dark, One Dark, GitHub Dark, Tokio Storm y Purple.
7. El usuario selecciona un tema con las flechas y confirma con `Enter`; el tema se aplica a la tabla, formularios y diálogos, y se guarda inmediatamente como `theme` en `sessions.toml`.
8. Si no se especifica un tema, se usa `Tokio Night`.
8. La esquina inferior derecha muestra la versión `v1.0.0`.

## Configuración

1. `Ctrl+o` abre un diálogo de configuración con un menú a la izquierda y el detalle a la derecha.
2. El menú contiene `Opciones generales`, donde se puede elegir el idioma español o inglés.
3. El mismo panel permite elegir entre abrir la conexión en una pestaña de la misma ventana de terminal o en una ventana nueva.
4. El mismo panel permite activar o desactivar el orden descendente de sesiones por uso.
5. El mismo panel permite activar o desactivar las esquinas redondeadas de paneles y diálogos.
6. Los ajustes se guardan al confirmar con `Enter`.

## Compatibilidad Linux

1. En Linux, la conexión SSH se ejecuta en la terminal actual para no depender de un emulador de terminal específico.
2. La interfaz se suspende antes de conectar y se restaura después de terminar la sesión SSH.

## Búsqueda y filtrado

1. Sobre la tabla se muestra una barra con un icono de lupa y un texto de ayuda tenue.
2. Al pulsar `Ctrl+f`, el panel de filtrado queda activo y el usuario puede escribir texto; la tabla se filtra en vivo por cualquier columna.
3. Al escribir `/columna filtro`, la tabla filtra en vivo por `nombre`, `host`, `usuario`, `puerto` o `identidad`.
4. La búsqueda no distingue mayúsculas y minúsculas, y la navegación solo recorre las filas visibles.
5. El panel de listado muestra el número total de sesiones y el número de sesiones filtradas.
6. Al confirmar o cancelar la búsqueda, el panel de listado vuelve a estar activo.
7. Si una consulta `/columna filtro` contiene una columna inexistente, no se aplica filtrado y se muestra el error correspondiente.

## Fuera de alcance

Almacenar secretos y administrar claves SSH.
