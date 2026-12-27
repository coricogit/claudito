//! Traer delante la ventana de una sesión (su terminal, su editor o la app de Claude), y saber si Windows pide silencio.
use std::collections::{HashMap, HashSet};
use windows_sys::Win32::{Foundation::*, System::{Diagnostics::ToolHelp::*, LibraryLoader::*}, UI::{Input::KeyboardAndMouse::*, Shell::SHQueryUserNotificationState, WindowsAndMessaging::*}};

/// {proceso: (su padre, su programa)}.
pub type Procesos = HashMap<u32, (u32, String)>;

/// ¿Hay que mirar más arriba aunque tenga ventana? Las consolas, sí; pero claude.exe también es la app de escritorio, y su ventana es la que se busca: solo se
/// salta el de la propia sesión.
fn se_salta(p: u32, sesion: u32, t: &Procesos) -> bool {
    match t.get(&p).map_or("", |x| &*x.1) {
        "claude.exe" => p == sesion,
        n => matches!(n, "cmd.exe" | "powershell.exe" | "pwsh.exe" | "bash.exe" | "sh.exe" | "node.exe" | "conhost.exe" | "openconsole.exe" | "wsl.exe" | "wslhost.exe"),
    }
}

/// La ventana que hay que traer, subiendo de padre en padre.
pub fn elegir(sesion: u32, t: &Procesos, ventanas: &HashMap<u32, Vec<isize>>) -> Option<isize> {
    let (mut v, mut p) = (vec![], sesion);
    let mut vistos = HashSet::new();
    while let Some((padre, _)) = t.get(&p).filter(|_| p != 0 && vistos.insert(p)) {
        v.push(p);
        p = *padre;
    }
    let suya = |p: &u32| ventanas.get(p).and_then(|w| w.first()).copied();
    // Y si no, la de una consola propia, que no es de ningún antepasado.
    v.iter().filter(|p| !se_salta(**p, sesion, t)).find_map(suya).or_else(|| v.iter().find_map(suya))
}

fn procesos() -> Procesos {
    let mut t = Procesos::new();
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if s == INVALID_HANDLE_VALUE {
            return t;
        }
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut hay = Process32FirstW(s, &mut e);
        while hay != 0 {
            let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            t.insert(e.th32ProcessID, (e.th32ParentProcessID, String::from_utf16_lossy(&e.szExeFile[..n]).to_lowercase()));
            hay = Process32NextW(s, &mut e);
        }
        CloseHandle(s);
    }
    t
}

unsafe extern "system" fn una(h: HWND, lp: LPARAM) -> i32 {
    unsafe {
        // Sin diálogos ni ventanitas: esas tienen dueña.
        if IsWindowVisible(h) != 0 && GetWindowTextLengthW(h) > 0 && GetWindow(h, GW_OWNER).is_null() {
            let mut pid = 0;
            GetWindowThreadProcessId(h, &mut pid);
            (*(lp as *mut HashMap<u32, Vec<isize>>)).entry(pid).or_default().push(h as isize);
        }
        1
    }
}

/// true si encontró alguna.
pub fn traer(sesion: u32) -> bool {
    let mut v = HashMap::new();
    unsafe { EnumWindows(Some(una), &raw mut v as isize) };
    let Some(h) = elegir(sesion, &procesos(), &v).map(|h| h as HWND) else { return false };
    unsafe {
        if IsIconic(h) != 0 {
            ShowWindow(h, SW_RESTORE);
        }
        BringWindowToTop(h);
        if SetForegroundWindow(h) == 0 {
            // Windows solo deja cambiar la de delante a quien recibió la última tecla: un toque de Alt, que no hace nada más.
            keybd_event(VK_MENU as u8, 0, 0, 0);
            keybd_event(VK_MENU as u8, 0, KEYEVENTF_KEYUP, 0);
            SetForegroundWindow(h);
        }
    }
    true
}

fn no_molestar() -> bool {
    type Consulta = unsafe extern "system" fn(*const u64, *const u8, *const u8, *mut u32, *mut u32, *mut u32) -> i32;
    // El perfil de «horas de silencio»: 0 es apagado. Sin documentar, pero igual desde Windows 10 1803; si algún día falla, solo cuentan las presentaciones.
    const PERFIL: u64 = 0x0D83_063E_A3BF_1C75;
    unsafe {
        let n = GetModuleHandleW(comun::ventana::ancho("ntdll.dll").as_ptr());
        let Some(f) = GetProcAddress(n, c"NtQueryWnfStateData".as_ptr().cast()) else { return false };
        let f: Consulta = std::mem::transmute(f);
        let (mut sello, mut v, mut largo) = (0, 0, 4);
        f(&PERFIL, std::ptr::null(), std::ptr::null(), &mut sello, &mut v, &mut largo) == 0 && largo >= 4 && v != 0
    }
}

/// «No molestar» puesto, o una presentación.
pub fn silencio() -> bool {
    let mut s = 0;
    no_molestar() || unsafe { SHQueryUserNotificationState(&mut s) } == 0 && s == windows_sys::Win32::UI::Shell::QUNS_PRESENTATION_MODE
}
