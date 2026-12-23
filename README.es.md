# Claudito: Claude Code como compañero de escritorio para Windows 11

Un muñequito en pixel art en tu escritorio de Windows que muestra lo que está
haciendo [Claude Code](https://claude.com/claude-code), con un sombrero o casco
distinto para cada tipo de trabajo.

*[Read in English](README.md)* · ¿Usas KDE Plasma? Mira [claudito-plasma](https://github.com/coricogit/claudito-plasma). En Omarchy: [omarchy-claudito](https://github.com/coricogit/omarchy-claudito).

| Claude Code está… | Sombrero | Animación |
|---|---|---|
| Pensando tu mensaje | Gorrito con hélice | La hélice gira, mira hacia arriba, «…» |
| Editando o escribiendo archivos | Casco de obra | Martillea con chispas |
| Ejecutando comandos en la terminal | Casco de minero | Teclea en el portátil, linterna encendida |
| Leyendo o buscando código | Gorro de detective | Mueve la lupa |
| Buscando en internet | Salacot de explorador | Camina en el sitio |
| Lanzando subagentes | Gorra de capitán | Levanta una banderita |
| Planificando o con tareas | Sombrero de mago | Destellos |
| Creando artifacts, skills o usando MCP | Boina | Pinta |
| Esperando tu permiso o tu respuesta | (mantiene el que llevaba) | Saluda, con un «!» |
| Una herramienta falló | — | Gota de sudor, ojos `> <` |
| Compactando la conversación | — | Aplasta una caja de papeles |
| Terminó | Gorro de fiesta | Salta entre confeti |
| 10 minutos sin actividad | Gorro de dormir | Zzz |

Claudito vive en una ventana transparente y sin bordes que se queda por encima
de las demás. Encima, un bocadillo dice qué está haciendo y en qué proyecto.

## Instalación

Descarga **Claudito-Setup** de la
[última versión](https://github.com/coricogit/claudito/releases/latest) y
ejecútalo. No necesita Python ni permisos de administrador, conecta Claudito
con Claude Code y se quita desde *Configuración > Aplicaciones*. No está
firmado, así que Windows puede mostrar el aviso azul «Windows protegió su PC»:
*Más información > Ejecutar de todas formas*.

Desde la versión 1.1.0 se actualiza solo: cada pocas horas busca una versión
nueva en GitHub, comprueba la descarga y la instala cuando Claude Code está en
reposo. Se desactiva con *Actualizar automáticamente* en el menú de la bandeja.
La 1.0.0 todavía no lo hace: ejecuta una vez el instalador nuevo.

Las actualizaciones van firmadas. Claudito solo instala un instalador firmado
con una de las claves de `windows/update_keys.py`, que se firma fuera de GitHub
con `installer/sign.py`. Así, aunque alguien entrara en la cuenta de GitHub, no
podría colar un instalador suyo en las copias instaladas.

Hace falta que Claude Code se ejecute en este ordenador: el comando `claude` en
una terminal o una sesión **Local** en la pestaña Code de la aplicación de
escritorio de Claude. Las sesiones en la nube no ejecutan tus hooks locales,
así que Claudito no se entera de ellas.

### Si ya tenías Claudito desde el código fuente

Ejecuta el instalador: cierra la copia antigua, pasa los hooks y el inicio con
Windows a la nueva y conserva tus ajustes. Después:

- cierra las sesiones de Claude Code que estuvieran abiertas (o ejecuta
  `/hooks` en ellas) antes de borrar la carpeta antigua: pueden seguir usando
  su hook
- borra la carpeta antigua y nada más. No ejecutes su
  `install.py --uninstall`: desconectaría también la copia nueva. Si ya lo
  hiciste, vuelve a ejecutar el instalador

### Desde el código fuente

Necesitas [Python 3.9+](https://www.python.org/downloads/windows/) (marca
**Add python.exe to PATH**).

```powershell
git clone https://github.com/coricogit/claudito.git $HOME\src\claudito
py $HOME\src\claudito\windows\install.py
```

También puedes hacer doble clic en `windows\instalar.bat`, que hace lo mismo y
guarda el resultado en `windows\install.log`.

El instalador:

- instala PySide6 para ese Python si falta
- añade `windows\claudito_hook.py` como hook asíncrono de Claude Code y
  `windows\claudito_statusline.py` como línea de estado en
  `%USERPROFILE%\.claude\settings.json` (respeta el resto de tus ajustes y
  hooks, no toca una línea de estado que ya tengas y guarda una copia en
  `settings.json.claudito-backup`)
- hace que Claudito arranque al iniciar sesión (`--no-autostart` para evitarlo)
- lo abre (`--no-start` para no abrirlo)

Las sesiones nuevas de Claude Code cogen los hooks solas. En una sesión de
terminal que ya estaba abierta, ejecuta `/hooks` una vez; en la aplicación de
escritorio, abre una sesión nueva.

Para actualizar: `git pull` y vuelve a ejecutar `install.py` (las rutas de los
hooks quedan guardadas en `settings.json`, así que no muevas la carpeta o
reinstala si la mueves). Para quitarlo todo:
`py windows\install.py --uninstall`.

## Uso

**El muñeco** empieza en la esquina inferior derecha de tu pantalla principal.

- arrástralo a donde quieras: recuerda dónde lo dejaste, también al reiniciar
- haz clic y da un saltito; si Claude te está esperando o acaba de terminar,
  además trae al frente la terminal o la aplicación de esa sesión (lo mismo al
  hacer clic en un aviso)
- clic derecho para el menú
- **Win+Alt+C** lo muestra o lo oculta desde cualquier sitio (se desactiva en
  el menú)

Encima lleva un **bocadillo** con lo que hace y en qué proyecto (en *Rótulo*
puedes volver al rótulo clásico de debajo, o dejarlo solo para cuando algo
cambia o pasas el ratón). Al terminar, el bocadillo se convierte en un **cartel
de madera** con el resumen: cuánto ha tardado, líneas añadidas y quitadas,
archivos tocados, comandos y errores.

Cuando lanza **subagentes**, salen Clauditos pequeños detrás de él, cada uno
con el sombrero de lo que hace, y se van cuando terminan.

Una **pila** sobre la cabeza muestra el límite del plan más cercano a
agotarse: al pasar el ratón, y siempre a partir del 80 %, cuando además suda
mientras trabaja. Al llegar al 100 % se echa a dormir y dice a qué hora
vuelve.

**Gravedad** (en el menú, desactivada al empezar): al soltarlo cae con un
rebote hasta la barra de tareas o hasta el borde de la ventana que tenga
debajo, se queda ahí sentado con las piernas colgando y se mueve con ella. Si
la cierras, minimizas o maximizas, vuelve a caer.

En *Color* puedes cambiar el color del cuerpo: coral, Kanagawa, menta,
medianoche o el color de acento de Windows. Lo llevan también el icono de la
bandeja y el panel de uso.

**El icono de la bandeja** es un mini Claudito cuya cara sigue lo que hace
Claude: dormido, concentrado mientras trabaja, contento cuando termina y
preocupado si algo falla. Le sale un **!** naranja cuando Claude Code te está
esperando. Pasa el ratón por encima para ver qué hace Claude, cuántos tokens
ha escrito hoy y cuánto llevas usado de los límites de 5 horas y semanal de tu
plan y, cuando la ventana de 5 horas se agotaría antes de reiniciarse, a qué
hora. A partir del 80 % pone cara de agobio.

- **clic**: el panel de uso
- **clic central**: mostrar u ocultar el muñeco
- **clic derecho**: mostrar el muñeco, uso, tamaño (pequeño / mediano /
  grande), color, rótulo, ropa, siempre encima, avisos y sonidos, ocultar
  con apps a pantalla completa, ocultar en juegos (también en ventana), callarse con «No molestar», gravedad, atajo
  Win+Alt+C, iniciar con Windows, salir

**Estaciones**: Claudito se viste según la estación de donde vives (por el
país de la configuración de Windows, así que acierta en los dos hemisferios).
El gorro sale cuando no lleva uno de trabajo (también dormido, en lugar del
gorro de dormir); el traje, siempre. El icono de la bandeja y la carita del
panel de uso llevan los dos. En *Ropa*, en el menú, puedes elegir otra, quitarle
cualquiera de las dos prendas o no disfrazarlo en fechas especiales.

| Estación | Gorro | Traje |
|---|---|---|
| Primavera | Corona de flores | Peto de jardinero |
| Verano | Sombrero de paja | Camisa hawaiana |
| Otoño | Gorro de bellota con una hoja | Suéter tejido |
| Invierno | Gorro de lana con pompón | Bufanda |

**Fechas especiales**: mientras duran, mandan sobre la estación.

| Fecha | Cuándo | Gorro | Traje |
|---|---|---|---|
| San Valentín | 13 y 14 de febrero | Diadema de corazones | Suéter rosa con corazones |
| Fiestas patrias (México) | 13 al 16 de septiembre | Sombrero | Tricolor con el águila |
| Halloween | 24 al 31 de octubre | Sombrero de bruja | Calabaza |
| Día de Muertos (México y Centroamérica) | 1 y 2 de noviembre | Corona de cempasúchil | Traje de catrín |
| Navidad | 1 de diciembre al 6 de enero | Gorro de Santa | Suéter navideño |

**Varias sesiones**: cada sesión despierta tiene su Claudito, un poco más
pequeño y con su proyecto debajo; delante va la que te necesita, después las
que trabajan y al final las inactivas. Con más de tres, el resto se cuenta
como «+2». Haz clic en uno para ir a su ventana.

**Avisos**: Windows te avisa cuando Claude lleva más de 5 segundos
esperándote y cuando termina una tarea de un minuto o más. El aviso se quita
solo a los 5 segundos. De los permisos en la aplicación de escritorio de Claude
ya avisa la propia aplicación.

**Antes del límite** (en *Avisos*): una vez por ventana de 5 horas, cuando al
ritmo actual llegarías antes de que se reinicie, o al 90 %; y una vez por semana
si la semana va 10 puntos por encima de un ritmo parejo (pasado el 25 %).

**Mientras Claude espera un permiso**, el bocadillo dice qué quiere hacer
(«Quiere ejecutar») y enseña el comando o el archivo que pide.

**Responder permisos** (en el menú, desactivado al empezar): botones
**Permitir una vez** y **Denegar** en el bocadillo, con el comando entero. La
terminal pregunta igual y cuenta la primera respuesta. Los comandos demasiado
largos para verse enteros, los que esconden caracteres y las ediciones de
archivos solo se responden en la terminal, y no hay «permitir siempre». Añade
un hook más a Claude Code, `windows\claudito_answer.py` en
`PermissionRequest`, que espera el botón hasta 10 minutos; si respondes en la
terminal, o Claudito no está abierto, termina sin decidir nada. Vale para las
sesiones que empiecen después de activarlo.

**Progreso de tareas**: cuando Claude Code lleva una lista de tareas, el
bocadillo dice en cuál va («Tarea 4 de 7»).

**Sonidos** (en *Avisos*, desactivados al empezar): un pitido 8-bit cuando
Claude empieza a esperarte y otro al terminar una tarea de 10 segundos o más.

**No molestar**: con el «No molestar» de Windows activado o durante una
presentación, Claudito se esconde y no avisa ni suena; queda solo el icono de
la bandeja. Se desactiva con *Callarse con «No molestar»*.

**Pantalla completa**: el muñeco se oculta mientras un juego, un vídeo o una
presentación ocupa su pantalla.

Si no ves el icono, está bajo la flecha **^** de la barra de tareas.
Arrástralo a la barra o actívalo en *Configuración > Personalización > Barra
de tareas > Otros iconos de la bandeja del sistema*.

`windows\reiniciar.bat` cierra Claudito y lo vuelve a abrir.

## Panel de uso

Haz clic en el icono de la bandeja. Arriba, el muñeco, tu plan y lo que está
haciendo Claude; debajo, dos pestañas (teclas **1** y **2**; **Esc** lo cierra).

**Ahora**:

- una tarjeta por cada límite del plan, ventana de 5 horas y semana, una al
  lado de otra: un anillo con el porcentaje, cuándo se reinicia y una línea de
  cómo va. En la de 5 horas, a qué hora llegarías al 100 % al ritmo de la última
  media hora; en la semana, cuántos puntos vas por encima o por debajo de un
  ritmo parejo hasta el reinicio, con una marca en el anillo donde estarías a
  ese ritmo (pasa el ratón por la línea para ver el % por día que te queda). La
  tarjeta se pone roja cuando conviene mirarla
- la sesión actual de Claude Code: nombre, modelo y proyecto, contexto usado,
  tiempo con líneas añadidas y quitadas, y el coste equivalente en API
- tu cuenta (el correo, oculto hasta que haces clic)

**Actividad** (con los dos límites en un solo anillo arriba):

- **hoy con Claude**: cuánto tiempo ha trabajado, en una línea de tiempo con el
  color de lo que hizo (editar, terminal, leer, web…), contando una sola vez las
  sesiones que van a la vez. Sale de los historiales de sesión, así que cuenta
  también el tiempo de antes de abrir Claudito
- tokens escritos y leídos, respuestas y sesiones de hoy, 7 y 30 días
- una gráfica de 14 días (desde el primer día con datos; hasta tener 14, el
  título dice cuántos lleva) y los proyectos y modelos que más usas
- un calendario de actividad de las últimas 20 semanas, tu racha de días
  seguidos y unos logros (una semana seguida, 1 M de tokens, 100 sesiones,
  noctámbulo, maratón de 3 horas), calculados con todos tus historiales

Y en las dos, un botón para abrir tu página de uso en claude.ai. Se cierra al hacer clic fuera. Todo sale de archivos que Claude Code guarda en
tu ordenador (`~/.claude.json` y los historiales de sesión de
`~/.claude\projects`); no se envía nada de eso a ningún sitio. La sesión y los límites del plan llegan por la línea de estado de Claude Code,
que se ejecuta en la terminal pero no en la pestaña Code de la aplicación de
escritorio de Claude. Si llevas más de 5 minutos sin línea de estado (porque
solo usas la app), Claudito pide los límites a Anthropic, igual que `/usage`,
con la sesión que Claude Code guarda en `~/.claude\.credentials.json`: como
mucho una vez cada 5 minutos, solo esa consulta y sin renovar nunca el token
por su cuenta. Se desactiva con *Límites del plan desde Anthropic* en el menú
de la bandeja.

Con la app de escritorio, las sesiones que trabajan en un *worktree* llevan el
nombre de su repositorio y las conversaciones fuera de un proyecto, el de la
conversación.

## Cómo funciona

El hook, la línea de estado y los datos de uso de Claude Code son scripts de
Python escritos para Linux, los mismos que en [Claudito para KDE Plasma](https://github.com/coricogit/claudito-plasma);
Windows los ejecuta a través de `windows\compat.py`. El pixel art también viene
de los widgets de Plasma, guardado en `windows\qml\buddy` y `windows\qml\usage`:

| Pieza | Archivo de Windows | Código que usa |
|---|---|---|
| Hook | `windows\claudito_hook.py` | `claudito-hook` |
| Línea de estado | `windows\claudito_statusline.py` | `claudito-statusline` |
| Datos de uso | dentro de la aplicación, en un hilo | `claudito-usage` |
| Ventana del muñeco | `windows\qml\Buddy.qml` | `qml\buddy\Character.qml`, `hats.js`, `sprites.js`, `strings.js` |
| Panel de uso | `windows\qml\UsagePanel.qml` | `qml\usage\MiniClaudito.qml`, `strings.js` |
| Qué mostrar y avisos | `windows\activity.py` | — |
| Límites del plan en la bandeja | `windows\limits.py` | `claudito-usage` |
| Estaciones | `windows\seasons.py` | `Character.qml`, `sprites.js` |
| Detección de pantalla completa y de juegos | `windows\fullscreen.py` | — |
| Pronóstico del límite, ritmo semanal, el día de hoy | `windows\insights.py` (el mismo de Omarchy) | — |
| Actualizaciones (solo la copia instalada) | `windows\updater.py` | — |
| Gravedad | `windows\gravity.py` | — |
| Ir a la ventana de una sesión, «No molestar» | `windows\focus.py` | — |
| Sonidos | `windows\chimes.py` | — |
| Atajo Win+Alt+C | `windows\hotkey.py` | — |
| Colores del cuerpo | `windows\skins.py` | `Character.qml`, `MiniClaudito.qml` |
| Aplicación y bandeja | `windows\claudito.pyw` | — |

`windows\compat.py` apunta `$XDG_RUNTIME_DIR` y `$XDG_CACHE_HOME` de los
scripts a `%LOCALAPPDATA%`, así que todo queda en `%LOCALAPPDATA%\claudito`
(`state.json`, `statusline.json` y cachés). Además sustituye `fcntl` por
bloqueos de `msvcrt`, reintenta `os.replace` mientras la aplicación lee el
archivo, encuentra `claude.exe`/`claude.cmd` para `claude auth status` sin
abrir una consola y entiende rutas `C:\` al nombrar proyectos.

En Windows, Qt Quick dibuja con su renderizador por software: así la ventana
transparente funciona con cualquier tarjeta gráfica, y un sprite de 60 × 50
píxeles no cuesta nada. Con `CLAUDITO_GRAPHICS=d3d11` u `opengl` puedes probar
el renderizado por hardware.

Para abrirlo a mano: doble clic en `windows\claudito.pyw`, o
`pyw windows\claudito.pyw`. Ábrelo con `py` para ver los errores de QML en la
consola. Solo se ejecuta una copia a la vez.

Ningún hook avisa cuando respondes a un permiso, pulsas Esc o cierras la
terminal, así que `activity.py` también mira el estado que Claude Code guarda
en `~/.claude\sessions`. Esa carpeta es interna de Claude Code: si cambia,
Claudito vuelve a usar solo los hooks.

Si el hook falla, lo deja escrito en `%LOCALAPPDATA%\claudito\hook.log`; la
aplicación, en `claudito.log`, al lado.

Pruebas: `py -m unittest discover -s windows/tests`. Para probar una copia sin
tocar la tuya: `CLAUDITO_PROFILE=prueba` le da ajustes propios, y otro
`LOCALAPPDATA` una carpeta de datos propia.

El rótulo muestra nombres de archivo, patrones de búsqueda, dominios web y la
descripción de los comandos de terminal, nunca el contenido de los archivos.

## Licencia

[MIT](LICENSE). El instalador lleva además Python y Qt, con sus propias
licencias: [THIRD-PARTY.txt](installer/licenses/THIRD-PARTY.txt). Se construye
con `py installer\build.py`.

Claudito es un proyecto no oficial; Anthropic no lo hace ni lo respalda.
