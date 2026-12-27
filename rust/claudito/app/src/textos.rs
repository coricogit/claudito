//! Los textos, en español o en inglés según Windows.
use comun::{hora::{a_dias, local}, ventana::{en_espanol, signo_decimal}};

/// Clave, inglés, español.
const TEXTOS: &[(&str, &str, &str)] = &[
    // Los menús y los avisos.
    ("show", "Show Claudito", "Mostrar a Claudito"),
    ("usage", "Claude usage…", "Uso de Claude…"),
    ("size", "Size", "Tamaño"),
    ("small", "Small", "Pequeño"),
    ("medium", "Medium", "Mediano"),
    ("large", "Large", "Grande"),
    ("onTop", "Always on top", "Siempre encima"),
    ("hideFull", "Hide behind full-screen apps", "Ocultar con apps a pantalla completa"),
    ("hideGames", "Hide in games (also windowed)", "Ocultar en juegos (también en ventana)"),
    ("askLimits", "Plan limits from Anthropic (desktop app)", "Límites del plan desde Anthropic (app de escritorio)"),
    ("notifyLimit", "Before reaching the limit", "Antes de llegar al límite"),
    ("toastLimit", "Close to Claude's 5-hour limit", "Te acercas al límite de 5 horas de Claude"),
    ("toastLimitPace", "At this pace you'll reach it at {0}, before it resets at {1}.", "A este ritmo llegarás a las {0}, antes de que se reinicie a las {1}."),
    ("toastLimitPct", "{0} % used. It resets at {1}.", "{0} % usado. Se reinicia a las {1}."),
    ("toastWeek", "The week is going fast", "La semana va rápida"),
    ("toastWeekText", "{0} % used, {1} points over an even pace. To last until {2}: about {3} % a day.", "Llevas {0} %, {1} puntos por encima de un ritmo parejo. Para llegar al {2}: unos {3} % por día."),
    ("notify", "Notifications", "Avisos"),
    ("notifyWaiting", "When Claude needs you", "Cuando Claude te necesite"),
    ("notifyDone", "When a long task ends", "Al terminar una tarea larga"),
    ("season", "Clothes", "Ropa"),
    ("auto", "Automatic ({0})", "Automática ({0})"),
    ("none", "None", "Ninguna"),
    ("spring", "Spring", "Primavera"),
    ("summer", "Summer", "Verano"),
    ("autumn", "Autumn", "Otoño"),
    ("winter", "Winter", "Invierno"),
    ("wearHat", "Seasonal hat", "Gorro de estación"),
    ("wearOutfit", "Seasonal outfit", "Traje de estación"),
    ("wearHolidays", "Dress up for special dates", "Disfrazarse en fechas especiales"),
    ("christmas", "Christmas", "Navidad"),
    ("halloween", "Halloween", "Halloween"),
    ("muertos", "Day of the Dead", "Día de Muertos"),
    ("valentine", "Valentine's Day", "San Valentín"),
    ("patrias", "Mexican Independence Day", "Fiestas patrias"),
    ("toastWaiting", "Claude needs you", "Claude te necesita"),
    ("toastWaitingText", "It is waiting for your answer.", "Está esperando tu respuesta."),
    ("toastDone", "Claude has finished", "Claude ha terminado"),
    ("toastDoneText", "It took {0}.", "Ha tardado {0}."),
    ("autostart", "Start with Windows", "Iniciar con Windows"),
    ("update", "Update automatically", "Actualizar automáticamente"),
    ("toastUpdated", "Claudito has been updated", "Claudito se ha actualizado"),
    ("toastUpdatedText", "You now have version {0}.", "Ya tienes la versión {0}."),
    ("caption", "Caption", "Rótulo"),
    ("bubble", "Speech bubble", "Bocadillo"),
    ("classic", "Classic caption", "Rótulo clásico"),
    ("captionAuto", "Only when something happens", "Solo cuando algo cambia"),
    ("skin", "Colour", "Color"),
    ("coral", "Coral", "Coral"),
    ("kanagawa", "Kanagawa", "Kanagawa"),
    ("mint", "Mint", "Menta"),
    ("midnight", "Midnight", "Medianoche"),
    ("accent", "Windows accent colour", "Color de acento de Windows"),
    ("gravity", "Gravity (sits on windows)", "Gravedad (se sienta en las ventanas)"),
    ("sounds", "Sounds", "Sonidos"),
    ("hotkey", "Shortcut Win+Alt+C", "Atajo Win+Alt+C"),
    ("hotkeyTaken", "Another app is using Win+Alt+C.", "Otra aplicación está usando Win+Alt+C."),
    ("respectQuiet", "Keep quiet with Do not disturb", "Callarse con «No molestar»"),
    ("quit", "Quit", "Salir"),
    ("look", "Look", "Aspecto"),
    ("hide", "Hide", "Esconderse"),
    ("more", "More", "Más"),
    // Los mismos, para el menú estrecho de Omarchy.
    ("corto.usage", "Claude usage", "Uso de Claude"),
    ("corto.answer", "Answer permissions", "Responder permisos"),
    ("corto.hideFull", "In full screen", "En pantalla completa"),
    ("corto.hideGames", "In games", "En juegos"),
    ("corto.respectQuiet", "With Do not disturb", "Con «No molestar»"),
    ("corto.askLimits", "Limits from Anthropic", "Límites de Anthropic"),
    ("corto.notifyWaiting", "Claude needs you", "Claude te necesita"),
    ("corto.notifyDone", "A long task ends", "Acaba algo largo"),
    ("corto.notifyLimit", "Close to the limit", "Cerca del límite"),
    ("corto.gravity", "Sits on windows", "Se sienta en ventanas"),
    ("corto.wearHolidays", "Special dates", "Fechas especiales"),
    ("corto.update", "Update by itself", "Actualizarse solo"),
    ("corto.captionAuto", "Only on changes", "Solo si algo cambia"),
    ("corto.accent", "Accent colour", "Color de acento"),
    ("tipToday", "Today: {0} tokens written", "Hoy: {0} tokens escritos"),
    ("tipLimits", "Plan: {0}", "Plan: {0}"),
    ("tipForecast", "At this pace: 100 % at {0}", "A este ritmo: 100 % a las {0}"),
    ("already", "Claudito is already running (look in the tray).", "Claudito ya está abierto (búscalo en la bandeja)."),
    ("answer", "Answer permissions from Claudito", "Responder permisos desde Claudito"),
    // Lo que dice.
    ("di.wake", "Hi!", "¡Hola!"),
    ("di.thinking", "Thinking…", "Pensando…"),
    ("di.build", "Editing {0}", "Editando {0}"),
    ("di.buildPlain", "Editing files", "Editando archivos"),
    ("di.terminal", "Terminal: {0}", "Terminal: {0}"),
    ("di.terminalPlain", "In the terminal", "En la terminal"),
    ("di.search", "Reading {0}", "Leyendo {0}"),
    ("di.searchPlain", "Investigating the code", "Investigando el código"),
    ("di.explore", "Searching the web: {0}", "Buscando en la web: {0}"),
    ("di.explorePlain", "Exploring the web", "Explorando la web"),
    ("di.lead", "Leading agents: {0}", "Dirigiendo agentes: {0}"),
    ("di.leadPlain", "Leading agents", "Dirigiendo agentes"),
    ("di.plan", "Making a plan", "Haciendo un plan"),
    ("di.create", "Creating: {0}", "Creando: {0}"),
    ("di.createPlain", "Creating something", "Creando algo"),
    ("di.work", "Using {0}", "Usando {0}"),
    ("di.workPlain", "Working", "Trabajando"),
    ("di.waiting", "Waiting for you!", "¡Te necesito!"),
    ("di.oops", "Oops, that failed", "Uy, eso falló"),
    ("di.done", "Done!", "¡Listo!"),
    ("di.idle", "Ready", "Listo para ayudar"),
    ("di.compact", "Tidying up the conversation…", "Compactando la conversación…"),
    ("di.limitReached", "Plan limit reached", "Límite del plan alcanzado"),
    ("di.backAt", "back at {0}", "vuelvo a las {0}"),
    ("di.doneIn", "Done in {0}!", "¡Listo en {0}!"),
    ("di.summaryLines", "+{0} −{1} · {2} files", "+{0} −{1} · {2} archivos"),
    ("di.summaryFile", "+{0} −{1} · 1 file", "+{0} −{1} · 1 archivo"),
    ("di.summaryCmds", "{0} commands · {1} errors", "{0} comandos · {1} errores"),
    ("di.agents", "{0} subagents", "{0} subagentes"),
    ("di.tasks", "Task {0} of {1}", "Tarea {0} de {1}"),
    ("di.answerAllow", "Allow once", "Permitir una vez"),
    ("di.answerDeny", "Deny", "Denegar"),
    ("di.askBuild", "Wants to edit", "Quiere editar"),
    ("di.askTerminal", "Wants to run", "Quiere ejecutar"),
    ("di.askSearch", "Wants to read", "Quiere leer"),
    ("di.askExplore", "Wants to go to the web", "Quiere ir a la web"),
    ("di.askLead", "Wants to start an agent", "Quiere lanzar un agente"),
    ("di.askCreate", "Wants to create", "Quiere crear"),
    ("di.askTool", "Wants to use {0}", "Quiere usar {0}"),
    ("di.sleep", "Zzz…", "Zzz…"),
    // El panel de uso.
    ("uso.plan", "Claude {0}", "Claude {0}"),
    ("uso.loginUntil", "Signed in until {0}", "Sesión iniciada hasta el {0}"),
    ("uso.showEmail", "Show email", "Mostrar email"),
    ("uso.fiveHour", "5-hour window", "Ventana de 5 horas"),
    ("uso.forecastBefore", "At this pace you reach 100 % at {0}, before the reset", "A este ritmo llegas al 100 % a las {0}, antes del reinicio"),
    ("uso.forecastAfter", "At this pace you'd reach 100 % at {0}, after the reset", "A este ritmo llegarías al 100 % a las {0}, después del reinicio"),
    ("uso.pacePerDay", "To last until the reset: ~{0} % a day", "Para llegar al reinicio: ~{0} % por día"),
    ("uso.paceEven", "on pace", "vas al ritmo"),
    ("uso.paceOver", "{0} pts over the pace", "vas {0} pts por encima"),
    ("uso.paceUnder", "{0} pts under the pace", "vas {0} pts por debajo"),
    ("uso.paceMark", "Where an even pace to the reset would be", "Donde estarías con un ritmo parejo hasta el reinicio"),
    ("uso.m_build", "Editing", "Editando"),
    ("uso.m_terminal", "Terminal", "Terminal"),
    ("uso.m_search", "Reading", "Leyendo"),
    ("uso.m_explore", "Web", "Web"),
    ("uso.m_lead", "Agents", "Agentes"),
    ("uso.m_plan", "Planning", "Planeando"),
    ("uso.m_create", "Creating", "Creando"),
    ("uso.m_work", "Tools", "Herramientas"),
    ("uso.m_thinking", "Thinking", "Pensando"),
    ("uso.week", "This week", "Esta semana"),
    ("uso.resetsIn", "resets in {0}", "se reinicia en {0}"),
    ("uso.resetsAt", "resets {0}", "se reinicia el {0}"),
    ("uso.reset", "already reset", "ya se reinició"),
    ("uso.staleLimits", "Last reported {0} ago by Claude Code", "Último dato de Claude Code: hace {0}"),
    ("uso.session", "Current session", "Sesión actual"),
    ("uso.noSession", "No Claude Code session has reported yet.", "Ninguna sesión de Claude Code ha enviado datos todavía."),
    ("uso.costHint", "What this session would cost on the API. Your plan doesn't bill this.", "Lo que costaría esta sesión pagando por API. Tu plan no te lo cobra."),
    ("uso.usage", "Usage", "Uso"),
    ("uso.today", "Today", "Hoy"),
    ("uso.days7", "7 days", "7 días"),
    ("uso.days30", "30 days", "30 días"),
    ("uso.output", "Tokens written", "Tokens escritos"),
    ("uso.input", "Tokens read", "Tokens leídos"),
    ("uso.cacheRead", "From cache", "Desde caché"),
    ("uso.messages", "Replies", "Respuestas"),
    ("uso.sessions", "Sessions", "Sesiones"),
    ("uso.openUsage", "Usage on claude.ai", "Uso en claude.ai"),
    ("uso.refresh", "Refresh", "Actualizar"),
    ("uso.noData", "No usage yet", "Sin uso todavía"),
    ("uso.activity", "Activity", "Actividad"),
    ("uso.streak", "{0} days in a row", "{0} días seguidos"),
    ("uso.streakNone", "No streak yet: come back tomorrow", "Aún sin racha: vuelve mañana"),
    ("uso.bestStreak", "best: {0}", "mejor: {0}"),
    ("uso.dayTip", "{0} · {1} tokens", "{0} · {1} tokens"),
    ("uso.ach_streak7", "A week in a row", "Una semana seguida"),
    ("uso.ach_million", "1 M tokens written", "1 M de tokens escritos"),
    ("uso.ach_sessions100", "100 sessions", "100 sesiones"),
    ("uso.ach_nightOwl", "Night owl", "Noctámbulo"),
    ("uso.ach_nightOwlTip", "A session between 1 and 5 in the morning", "Una sesión entre la 1 y las 5 de la mañana"),
    ("uso.ach_marathon", "3-hour marathon", "Maratón de 3 horas"),
    ("uso.tabNow", "Now", "Ahora"),
    ("uso.tabActivity", "Activity", "Actividad"),
    ("uso.beforeShort", "100 % at {0}, before the reset", "100 % a las {0}, antes del reinicio"),
    ("uso.afterShort", "100 % at {0}, after the reset", "100 % a las {0}, tras el reinicio"),
    ("uso.reaches", "100 % at {0}", "100 % a las {0}"),
    ("uso.evenShort", "on pace", "al ritmo"),
    ("uso.overShort", "{0} pts over pace", "{0} pts sobre el ritmo"),
    ("uso.underShort", "{0} pts under pace", "{0} pts bajo el ritmo"),
    ("uso.context", "context of {0}", "contexto de {0}"),
    ("uso.cost", "API equivalent", "equiv. API"),
    ("uso.timeHint", "{0} of it generating", "{0} de ellos generando"),
    ("uso.dayTitle", "Today with Claude · {0}", "Hoy con Claude · {0}"),
    ("uso.dayNone", "Nothing with Claude yet today", "Hoy todavía nada con Claude"),
    ("uso.perDay", "Tokens written per day · 14 days", "Tokens escritos por día · 14 días"),
    ("uso.gathering", "Tokens written per day · gathering, {0} of {1} days", "Tokens escritos por día · recopilando, {0} de {1} días"),
    ("uso.projects", "Top projects · 30 days", "Proyectos con más uso · 30 días"),
    ("uso.models", "Models · 30 days", "Modelos · 30 días"),
    ("uso.noLimits", "Plan limits and reset times come from Claude Code in a terminal (the claude command). Start a session there and they'll show up; the Code tab of the Claude desktop app doesn't share them.", "Los límites del plan y cuándo se reinician llegan desde Claude Code en una terminal (comando claude). Abre una sesión ahí y aparecerán; la pestaña Code de la app de escritorio no los comparte."),
    ("uso.limitsProblem", "No limits from Anthropic for {0}: {1}", "Anthropic no da los límites desde hace {0}: {1}"),
    ("uso.problem_signin", "it refuses the sign-in. Open Claude Code so it renews it.", "no acepta el inicio de sesión. Abre Claude Code para que lo renueve."),
    ("uso.problem_server", "it answers with an error. Claudito keeps trying.", "responde con un error. Claudito lo sigue intentando."),
    ("uso.problem_answer", "its answer changed and Claudito can't read it. Look for a new version.", "su respuesta ha cambiado y Claudito no la entiende. Busca una versión nueva."),
    ("uso.problem_offline", "there's no connection. Claudito keeps trying.", "no hay conexión. Claudito lo sigue intentando."),
];

const DIAS: [[&str; 7]; 2] = [["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"], ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"]];
const MESES: [[&str; 12]; 2] = [["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"], ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"]];

pub fn t(clave: &str) -> &'static str {
    let es = en_espanol();
    TEXTOS.iter().find(|x| x.0 == clave).map_or("", |x| if es { x.2 } else { x.1 })
}

pub fn con(clave: &str, datos: &[&str]) -> String {
    let mut s = String::new();
    let mut resto = t(clave);
    // De una pasada: lo que venga de fuera puede llevar «{1}».
    while let Some(i) = resto.find('{') {
        let (n, cierra) = (resto[i + 1..].chars().next().and_then(|c| c.to_digit(10)), resto[i..].find('}').map_or(resto.len(), |j| i + j + 1));
        s += &resto[..i];
        s += n.and_then(|n| datos.get(n as usize)).copied().unwrap_or("");
        resto = &resto[cierra..];
    }
    s + resto
}

/// «3 h 20 min», «12 min» o «8 s»; con días si `dias`.
pub fn dura(s: f64, dias: bool) -> String {
    let s = s.max(0.0).round() as u64;
    let (d, h, m) = if dias { (s / 86400, s % 86400 / 3600, s % 3600 / 60) } else { (0, s / 3600, s % 3600 / 60) };
    match (d, h, m) {
        (0, 0, 0) => format!("{s} s"),
        (0, 0, m) => format!("{m} min"),
        (0, h, m) => format!("{h} h {m} min"),
        (d, h, _) => format!("{d} d {h} h"),
    }
}

/// Para el aviso de que acabó: también con los segundos.
pub fn dura_justa(s: f64) -> String {
    let n = s.max(0.0) as u64;
    if (60..3600).contains(&n) { format!("{} min {} s", n / 60, n % 60) } else { dura(n as f64, false) }
}

/// «16:00», o «mar 16:00» si no es dentro de un día.
pub fn hora(t: f64, ahora: f64) -> String {
    let l = local(t);
    if t - ahora < 86400.0 { l.hhmm() } else { format!("{} {}", DIAS[usize::from(en_espanol())][l.semana], l.hhmm()) }
}

/// «mar 16, 16:00».
pub fn dia_y_hora(t: f64) -> String {
    let l = local(t);
    format!("{} {}, {}", DIAS[usize::from(en_espanol())][l.semana], l.dia, l.hhmm())
}

/// De «2026-12-15»: «mar 15 dic».
pub fn dia_corto(f: &str) -> String {
    let n = |r: std::ops::Range<usize>| f.get(r).and_then(|x| x.parse::<i64>().ok()).unwrap_or(1);
    let (a, m, d, i) = (n(0..4), n(5..7), n(8..10), usize::from(en_espanol()));
    format!("{} {d} {}", DIAS[i][(a_dias(a, m, d) + 3).rem_euclid(7) as usize], MESES[i][(m - 1).clamp(0, 11) as usize])
}

/// «15 dic 2026».
pub fn fecha_larga(t: f64) -> String {
    let l = local(t);
    format!("{} {} {}", l.dia, MESES[usize::from(en_espanol())][usize::from(l.mes).clamp(1, 12) - 1], l.ano)
}

/// Con los miles y los decimales como en Windows.
pub fn numero(x: f64, decimales: usize) -> String {
    let coma = signo_decimal();
    let s = format!("{x:.decimales$}");
    let (entera, resto) = s.split_once('.').unwrap_or((&s, ""));
    let mil = if coma == "," { "." } else { "," };
    let n = entera.len();
    let e: String = entera.char_indices().flat_map(|(i, c)| [if i > 0 && (n - i) % 3 == 0 && !entera[..i].ends_with('-') { mil } else { "" }.to_owned(), c.to_string()]).collect();
    if resto.is_empty() { e } else { e + &coma + resto }
}

pub fn tokens(n: f64) -> String {
    match n {
        n if n >= 1e9 => numero(n / 1e9, 1) + " B",
        n if n >= 1e6 => numero(n / 1e6, 1) + " M",
        n if n >= 1e3 => numero(n / 1e3, 1) + " k",
        n => numero(n, 0),
    }
}

pub fn tanto(p: Option<f64>) -> String {
    p.map_or("?".into(), |p| format!("{p:.0} %"))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn los_textos_estan_completos() {
        let mut v = HashSet::new();
        for (k, en, es) in TEXTOS {
            assert!(v.insert(k), "{k} repetido");
            assert!(!en.is_empty() && !es.is_empty(), "{k}");
            assert_eq!(en.contains("{0}"), es.contains("{0}"), "{k}");
            assert_eq!(en.contains("{1}"), es.contains("{1}"), "{k}");
        }
    }

    #[test]
    fn lo_de_fuera_no_se_interpreta() {
        assert!(con("di.terminal", &["echo {0} {1}"]).ends_with(": echo {0} {1}"));
    }

    #[test]
    fn duraciones_y_numeros() {
        assert_eq!([8.0, 720.0, 12000.0, 200_000.0].map(|s| dura(s, true)), ["8 s", "12 min", "3 h 20 min", "2 d 7 h"]);
        assert_eq!([dura(200_000.0, false), dura_justa(75.9), dura_justa(3700.0)], ["55 h 33 min", "1 min 15 s", "1 h 1 min"]);
        let d = signo_decimal();
        let m = if d == "," { "." } else { "," };
        assert_eq!([numero(1_234_567.0, 0), numero(12.345, 2), numero(999.0, 0)], [format!("1{m}234{m}567"), format!("12{d}35"), "999".into()]);
        assert_eq!(tokens(1500.0), format!("1{d}5 k"));
        assert!(dia_corto("2026-12-15").ends_with("15 dic") || dia_corto("2026-12-15").ends_with("15 Dec"));
    }
}
