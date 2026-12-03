# Claudito para KDE Plasma 6

*[Read in English](README.md)*

Lo mismo que la versión 1.2 de Windows (y la 1.3 de Omarchy), como dos widgets de Plasma:

- **Claudito** (en el escritorio): el muñeco con un sombrero para cada tipo de trabajo.
  - Un **bocadillo** encima dice qué hace y en qué proyecto; también puedes usar el rótulo
    clásico debajo, o mostrarlo solo cuando algo cambia.
  - Al terminar, un **cartel de madera** resume la tarea: tiempo, líneas, archivos, comandos y errores.
  - Sus **subagentes** salen como Clauditos pequeños a su derecha; las **otras sesiones**
    despiertas, a su izquierda con su proyecto debajo.
  - Haz **clic** en un Claudito (o en el principal cuando te espera o acaba de terminar)
    para ir a la ventana de esa sesión.
  - Una **pila** sobre la cabeza muestra el límite del plan más cercano a agotarse:
    al pasar el ratón y siempre desde el 80 %, cuando además suda. Al 100 % se duerme hasta el reinicio.
  - **Estaciones**: gorro y traje según la estación donde vives (por tu zona horaria).
  - **Colores**: coral, Kanagawa, menta, medianoche o el acento de Plasma.
- **Claudito Usage** (en el panel): un mini Claudito que pone cara de lo que hace Claude, con un
  **!** cuando te espera, y el % de la ventana de 5 horas. Al abrirlo: límites del plan, la sesión
  actual, tokens, proyectos, modelos y la sección **Actividad** (calendario de 20 semanas, racha y logros).

**Avisos**: Plasma te avisa cuando Claude lleva más de 5 segundos esperándote y cuando termina una
tarea de un minuto o más, con un botón para ir a su ventana. **Sonidos** de 8 bits opcionales.
Con *No molestar* activado, Claudito se esconde y no avisa ni suena.

Todo se configura con clic derecho en Claudito > *Configurar Claudito…*.

## Instalación

Necesitas Plasma 6, `python3`, `jq` y `notify-send` (libnotify).

```bash
git clone https://github.com/coricogit/claudito.git ~/src/claudito
cd ~/src/claudito
git checkout plasma-1.3
./install.sh
```

El instalador:

- conecta Claude Code con `claudito-setup`: los hooks de `claudito-hook` y la línea de estado
  `claudito-statusline` en `~/.claude/settings.json` (respeta tus otros ajustes y guarda una copia)
- instala y arranca `claudito-watch.service`, un servicio de usuario que sigue a Claude Code,
  manda los avisos y toca los sonidos
- instala los dos widgets; añádelos con clic derecho > *Añadir widgets*

No muevas la carpeta después de instalar. Para actualizar: `git pull && ./install.sh`.
Para quitarlo todo: `./install.sh --uninstall`.

Gravedad, el autoactualizador y el atajo Win+Alt+C son solo de Windows.
