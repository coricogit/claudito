//! El icono de la bandeja, sus avisos y su menú. Su ventana escondida también se entera de los cambios de tema.
use crate::ventana::ancho;
use std::{cell::RefCell, ptr::null_mut, sync::OnceLock};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, System::{LibraryLoader::GetModuleHandleW, Power::RegisterSuspendResumeNotification, RemoteDesktop::*}, UI::Shell::*, UI::WindowsAndMessaging::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suceso {
    Clic,
    DobleClic,
    ClicMedio,
    /// Con el menú vacío: la app pone el suyo.
    ClicDerecho,
    /// Se pulsó un aviso.
    Aviso,
    /// El número que lleva la opción del menú.
    Menu(usize),
    Tema,
    /// Windows va a suspender: hay que contestarle ya, no luego.
    Suspender,
    Despertar,
    /// Win+L, o la vuelta.
    Bloqueo(bool),
    FinDeSesion,
}

pub const LADO: usize = 32;
const LLAMADA: u32 = WM_APP + 1;
/// Una línea del menú.
pub enum Linea {
    Opcion(usize, String),
    Marca(usize, String, bool),
    /// Solo se lee.
    Dato(String),
    Raya,
    Mas(String, Vec<Linea>),
}

type Menu = std::rc::Rc<dyn Fn() -> Vec<Linea>>;

const PULSO_AVISO: u32 = WM_USER + 5; // NIN_BALLOONUSERCLICK

struct Dentro {
    al_suceder: std::rc::Rc<dyn Fn(Suceso)>,
    menu: Menu,
    icono: HICON,
    texto: String,
}

thread_local! {
    static DENTRO: RefCell<Option<Dentro>> = const { RefCell::new(None) };
}

pub struct Bandeja {
    ventana: HWND,
}

fn barra_nueva() -> u32 {
    static M: OnceLock<u32> = OnceLock::new();
    *M.get_or_init(|| unsafe { RegisterWindowMessageW(ancho("TaskbarCreated").as_ptr()) })
}

/// Windows Bar cambió su aspecto: se manda a todas las ventanas, y solo lo entienden las de la bandeja de esta casa.
fn aspecto_nuevo() -> u32 {
    static M: OnceLock<u32> = OnceLock::new();
    *M.get_or_init(|| unsafe { RegisterWindowMessageW(ancho("CoricoAspecto").as_ptr()) })
}

pub(crate) fn avisar_del_aspecto() {
    unsafe { PostMessageW(HWND_BROADCAST, aspecto_nuevo(), 0, 0) };
}

fn copiar(destino: &mut [u16], texto: &str) {
    let mut t: Vec<u16> = texto.encode_utf16().take(destino.len() - 1).collect();
    t.push(0);
    destino[..t.len()].copy_from_slice(&t);
}

fn datos(ventana: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: ventana, uID: 1, ..Default::default() }
}

fn poner(ventana: HWND, que: NOTIFY_ICON_MESSAGE) {
    DENTRO.with_borrow(|d| {
        let Some(d) = d else { return };
        let mut n = datos(ventana);
        n.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        n.uCallbackMessage = LLAMADA;
        n.hIcon = d.icono;
        copiar(&mut n.szTip, &d.texto);
        unsafe { Shell_NotifyIconW(que, &n) };
    });
}

fn avisar(s: Suceso) {
    // Se suelta antes de llamar: quien escucha puede cambiar el icono.
    let f = DENTRO.with_borrow(|d| d.as_ref().map(|d| d.al_suceder.clone()));
    if let Some(f) = f {
        f(s);
    }
}

unsafe fn hacer_menu(lineas: &[Linea]) -> HMENU {
    unsafe {
        let m = CreatePopupMenu();
        for l in lineas {
            match l {
                Linea::Opcion(n, t) => AppendMenuW(m, MF_STRING, n + 1, ancho(t).as_ptr()),
                Linea::Marca(n, t, si) => AppendMenuW(m, if *si { MF_CHECKED } else { MF_STRING }, n + 1, ancho(t).as_ptr()),
                Linea::Dato(t) => AppendMenuW(m, MF_GRAYED, 0, ancho(t).as_ptr()),
                Linea::Raya => AppendMenuW(m, MF_SEPARATOR, 0, std::ptr::null()),
                Linea::Mas(t, dentro) => AppendMenuW(m, MF_POPUP, hacer_menu(dentro) as usize, ancho(t).as_ptr()),
            };
        }
        m
    }
}

/// Dónde sale un menú suelto: un punto de la pantalla, si va por encima de él y a qué lado: centrado (0), a su derecha (1) o a su izquierda (-1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Sitio { pub x: i32, pub y: i32, pub encima: bool, pub hacia: i8 }

/// Un menú de Windows en su propio hilo, para que la ventana que lo pide siga viva mientras está abierto. `al_elegir` se llama desde ese hilo.
pub fn menu(lineas: Vec<Linea>, s: Sitio, al_elegir: impl FnOnce(usize) + Send + 'static) {
    std::thread::spawn(move || unsafe {
        let clase = ancho("STATIC");
        let h = CreateWindowExW(WS_EX_TOOLWINDOW, clase.as_ptr(), clase.as_ptr(), WS_POPUP, s.x, s.y, 0, 0, null_mut(), null_mut(), GetModuleHandleW(std::ptr::null()), null_mut());
        let m = hacer_menu(&lineas);
        SetForegroundWindow(h);
        let alto = if s.encima { TPM_BOTTOMALIGN } else { TPM_TOPALIGN };
        let ancho = match s.hacia { 0 => TPM_CENTERALIGN, 1.. => TPM_LEFTALIGN, _ => TPM_RIGHTALIGN };
        let cual = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON | ancho | alto, s.x, s.y, 0, h, std::ptr::null());
        DestroyMenu(m);
        DestroyWindow(h);
        if cual > 0 {
            al_elegir(cual as usize - 1);
        }
    });
}

fn abrir_menu(h: HWND) {
    let Some(lineas) = DENTRO.with_borrow(|d| d.as_ref().map(|d| d.menu.clone())) else { return };
    let lineas = lineas();
    if lineas.is_empty() {
        return avisar(Suceso::ClicDerecho);
    }
    unsafe {
        let m = hacer_menu(&lineas);
        let (x, y) = crate::ventana::raton();
        SetForegroundWindow(h); // si no, el menú no se cierra al pulsar fuera
        let cual = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, x, y, 0, h, std::ptr::null());
        DestroyMenu(m);
        if cual > 0 {
            avisar(Suceso::Menu(cual as usize - 1));
        }
    }
}

unsafe extern "system" fn proceso(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        LLAMADA => match l as u32 {
            WM_LBUTTONUP => avisar(Suceso::Clic),
            WM_LBUTTONDBLCLK => avisar(Suceso::DobleClic),
            WM_MBUTTONUP => avisar(Suceso::ClicMedio),
            WM_RBUTTONUP => abrir_menu(h),
            PULSO_AVISO => avisar(Suceso::Aviso),
            _ => {}
        },
        WM_SETTINGCHANGE | WM_DWMCOLORIZATIONCOLORCHANGED => avisar(Suceso::Tema),
        WM_POWERBROADCAST => {
            match w as u32 {
                PBT_APMSUSPEND => avisar(Suceso::Suspender),
                PBT_APMRESUMESUSPEND | PBT_APMRESUMEAUTOMATIC => avisar(Suceso::Despertar),
                _ => {}
            }
            return 1;
        }
        WM_WTSSESSION_CHANGE => match w as u32 {
            WTS_SESSION_LOCK => avisar(Suceso::Bloqueo(true)),
            WTS_SESSION_UNLOCK => avisar(Suceso::Bloqueo(false)),
            _ => {}
        },
        WM_ENDSESSION if w != 0 => avisar(Suceso::FinDeSesion),
        _ if m == aspecto_nuevo() => avisar(Suceso::Tema),
        _ if m == barra_nueva() => poner(h, NIM_ADD), // el Explorador se reinició
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    0
}

impl Bandeja {
    /// En el hilo de la ventana: sus mensajes llegan por el mismo bucle.
    pub fn nueva(texto: &str, menu: impl Fn() -> Vec<Linea> + 'static, al_suceder: impl Fn(Suceso) + 'static) -> Self {
        unsafe {
            let modulo = GetModuleHandleW(std::ptr::null());
            let clase = ancho("CoricoBandeja");
            let c = WNDCLASSW { lpfnWndProc: Some(proceso), hInstance: modulo, lpszClassName: clase.as_ptr(), ..Default::default() };
            RegisterClassW(&c);
            // Una ventana normal que nunca se enseña: las de solo mensajes no reciben los cambios de tema.
            let ventana = CreateWindowExW(WS_EX_TOOLWINDOW, clase.as_ptr(), clase.as_ptr(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), modulo, null_mut());
            DENTRO.set(Some(Dentro {
                al_suceder: std::rc::Rc::new(al_suceder),
                menu: std::rc::Rc::new(menu),
                icono: null_mut(),
                texto: texto.to_owned(),
            }));
            poner(ventana, NIM_ADD);
            WTSRegisterSessionNotification(ventana, NOTIFY_FOR_THIS_SESSION);
            RegisterSuspendResumeNotification(ventana, DEVICE_NOTIFY_WINDOW_HANDLE); // para los PC con «suspensión moderna»
            Self { ventana }
        }
    }

    /// `rgba`: LADO × LADO puntos, sin multiplicar por su transparencia.
    pub fn cambiar(&self, texto: &str, rgba: &[u8]) {
        let nuevo = icono(rgba);
        let viejo = DENTRO.with_borrow_mut(|d| {
            let d = d.as_mut()?;
            texto.clone_into(&mut d.texto);
            Some(std::mem::replace(&mut d.icono, nuevo))
        });
        poner(self.ventana, NIM_MODIFY);
        if let Some(v) = viejo.filter(|v| !v.is_null()) {
            unsafe { DestroyIcon(v) };
        }
    }

    pub fn aviso(&self, titulo: &str, texto: &str) {
        let mut n = datos(self.ventana);
        n.uFlags = NIF_INFO;
        n.dwInfoFlags = NIIF_INFO;
        copiar(&mut n.szInfoTitle, titulo);
        copiar(&mut n.szInfo, texto);
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &n) };
    }

    /// Con un dibujo propio, como el del icono.
    pub fn aviso_con(&self, titulo: &str, texto: &str, rgba: &[u8]) {
        let mut n = datos(self.ventana);
        n.uFlags = NIF_INFO;
        n.dwInfoFlags = NIIF_USER | NIIF_LARGE_ICON;
        n.hBalloonIcon = icono(rgba);
        copiar(&mut n.szInfoTitle, titulo);
        copiar(&mut n.szInfo, texto);
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &n); // Windows se queda con una copia
            DestroyIcon(n.hBalloonIcon);
        }
    }

    /// Quita el aviso, también del centro de notificaciones.
    pub fn quitar_aviso(&self) {
        let mut n = datos(self.ventana);
        n.uFlags = NIF_INFO;
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &n) };
    }
}

impl Drop for Bandeja {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &datos(self.ventana));
            DestroyWindow(self.ventana);
            if let Some(d) = DENTRO.take().filter(|d| !d.icono.is_null()) {
                DestroyIcon(d.icono);
            }
        }
    }
}

fn icono(rgba: &[u8]) -> HICON {
    assert_eq!(rgba.len(), LADO * LADO * 4);
    let bgra: Vec<u8> = rgba.as_chunks::<4>().0.iter().flat_map(|p| [p[2], p[1], p[0], p[3]]).collect();
    unsafe {
        let color = CreateBitmap(LADO as i32, LADO as i32, 1, 32, bgra.as_ptr().cast());
        let mascara = CreateBitmap(LADO as i32, LADO as i32, 1, 1, [0u8; LADO * LADO / 8].as_ptr().cast());
        let i = CreateIconIndirect(&ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mascara, hbmColor: color });
        DeleteObject(color);
        DeleteObject(mascara);
        i
    }
}
