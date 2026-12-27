//! Ventanas dibujadas en memoria, sin abrir nada en la pantalla.
use slint::platform::{software_renderer::*, update_timers_and_animations, Platform, WindowAdapter, WindowEvent};
use slint::{PhysicalSize, PlatformError, Rgb8Pixel};
use std::{cell::RefCell, path::Path, rc::Rc, time::Duration, time::Instant};

type Ventanas = Rc<RefCell<Vec<Rc<MinimalSoftwareWindow>>>>;
struct EnMemoria(Instant, Ventanas);

impl Platform for EnMemoria {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        let v = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        self.1.borrow_mut().push(v.clone());
        Ok(v)
    }
    fn duration_since_start(&self) -> Duration {
        self.0.elapsed()
    }
}

pub struct Camara(Ventanas);

impl Camara {
    /// Antes de crear ninguna ventana.
    pub fn nueva() -> Self {
        let v = Ventanas::default();
        slint::platform::set_platform(Box::new(EnMemoria(Instant::now(), v.clone()))).expect("plataforma");
        Self(v)
    }

    /// La última ventana creada, ya enseñada: espera a que acaben sus animaciones y la guarda en un PNG.
    pub fn foto(&self, archivo: &Path, escala: f32, medida: impl FnOnce() -> (f32, f32)) {
        self.foto_de(&self.ultima(), None, archivo, escala, medida);
    }

    /// Las ventanas, en el orden en que se crearon.
    pub fn ventana(&self, i: usize) -> Rc<MinimalSoftwareWindow> {
        self.0.borrow()[i].clone()
    }

    pub fn ultima(&self) -> Rc<MinimalSoftwareWindow> {
        self.0.borrow().last().expect("ventana").clone()
    }

    /// Con `detras`, encima de esa imagen, pegada a su borde de abajo.
    pub fn foto_de(&self, w: &Rc<MinimalSoftwareWindow>, detras: Option<&image::RgbImage>, archivo: &Path, escala: f32, medida: impl FnOnce() -> (f32, f32)) {
        w.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: escala });
        let fin = Instant::now() + Duration::from_millis(900);
        while Instant::now() < fin {
            update_timers_and_animations();
            std::thread::sleep(Duration::from_millis(20));
        }
        let m = medida();
        let (an, al) = ((m.0 * escala).round() as u32, (m.1 * escala).ceil() as u32);
        w.set_size(PhysicalSize::new(an, al));
        update_timers_and_animations();
        if let Some(d) = detras {
            let mut b = vec![PremultipliedRgbaColor::default(); (an * al) as usize];
            w.request_redraw();
            w.draw_if_needed(|r| {
                r.render(&mut b, an as usize);
            });
            let v = image::RgbImage::from_fn(an, al, |x, y| {
                let (p, q) = (b[(y * an + x) as usize], d.get_pixel_checked(x, (d.height() + y).saturating_sub(al)).copied().unwrap_or(image::Rgb([90; 3])));
                let k = |c: u8, f: u8| (u16::from(c) + u16::from(f) * (255 - u16::from(p.alpha)) / 255).min(255) as u8;
                image::Rgb([k(p.red, q[0]), k(p.green, q[1]), k(p.blue, q[2])])
            });
            v.save(archivo).expect("png");
            println!("{} {an}x{al}", archivo.display());
            return;
        }
        let mut b = vec![Rgb8Pixel::default(); (an * al) as usize];
        w.request_redraw();
        w.draw_if_needed(|r| {
            r.render(&mut b, an as usize);
        });
        let v = b.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        image::RgbImage::from_raw(an, al, v).expect("medidas").save(archivo).expect("png");
        println!("{} {an}x{al}", archivo.display());
    }
}
