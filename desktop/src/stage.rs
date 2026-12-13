#[cfg(windows)]
extern "C" {
    fn CreateStage(root: isize) -> isize;
    fn PositionStage(host: isize, x: i32, y: i32, w: i32, h: i32);
    fn StageOccupied(host: isize) -> bool;
    fn OpenView(host: isize, texture: i64, out: *mut isize) -> i32;
    fn ResizeView(display: isize, w: i32, h: i32, frames: *mut i32) -> i32;
    fn CloseView(display: isize);
}

#[derive(Default)]
pub struct Stage {
    pub host: isize,
    #[cfg(windows)]
    display: isize,
    #[cfg(windows)]
    texture: i64,
    #[cfg(windows)]
    rect: [i32; 4],
}

impl Stage {
    pub fn new(window: &tauri::WebviewWindow) -> tauri::Result<Self> {
        #[cfg(windows)]
        {
            let host = unsafe { CreateStage(window.hwnd()?.0 as isize) };
            if host == 0 {
                return Err(std::io::Error::last_os_error().into());
            }
            Ok(Self {
                host,
                ..Self::default()
            })
        }
        #[cfg(target_os = "macos")]
        {
            let _ = window;
            Ok(Self { host: 1 })
        }
    }
    pub fn occupied(&self) -> bool {
        #[cfg(windows)]
        unsafe {
            StageOccupied(self.host)
        }
        #[cfg(target_os = "macos")]
        false
    }
    #[cfg(target_os = "macos")]
    pub fn update(&mut self, _rect: [i32; 4], _token: i64) -> Result<(), String> {
        Ok(())
    }

    // Called only by synchronous UI commands or window events on the event loop.
    #[cfg(windows)]
    pub fn update(&mut self, rect: [i32; 4], token: i64) -> Result<(), String> {
        let [x, y, w, h] = rect;
        unsafe {
            if self.display != 0 && self.texture != token {
                CloseView(self.display);
                self.display = 0;
            }
            if self.rect != rect {
                PositionStage(self.host, x, y, w, h);
                self.rect = rect;
            }
            self.texture = token;
            if w <= 0 || h <= 0 || token == 0 {
                return Ok(());
            }
            let mut frames = 0;
            let mut hr = 0;
            if self.display == 0 {
                hr = OpenView(self.host, token, &mut self.display);
            }
            if hr >= 0 {
                hr = ResizeView(self.display, w, h, &mut frames);
            }
            if hr < 0 {
                if self.display != 0 {
                    CloseView(self.display);
                    self.display = 0;
                }
                return Err(format!("GPU 표시 오류 0x{hr:08X}"));
            }
            if std::env::var("LITEPLAY_TRACE").as_deref() == Ok("1") {
                crate::trace(&format!("stage={rect:?} submissions={frames}"));
            }
            Ok(())
        }
    }
}
