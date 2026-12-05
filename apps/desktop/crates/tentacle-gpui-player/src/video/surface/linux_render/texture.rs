//! La TEXTURE où mpv rend (un tampon d'image OpenGL à la taille de la place de la vidéo), et sa
//! relecture en mémoire : BGRA, 4 octets par pixel, ligne du HAUT en premier — le format de
//! `RenderImage` : GPUI la peint telle quelle. RGBA8 et non RGB8 : sous Mesa (llvmpipe), une texture
//! RGB8 sort NOIRE ; mpv écrit un alpha opaque partout (vérifié NVIDIA et Mesa, 0 pixel non opaque).
//!
//! Mesuré le 6 déc. 2026 (RTX 5090, EGL « device ») : rendu + relecture 0,75 ms en 1080p, 2,1 ms
//! en 4K (H.264), 4,4 ms en 4K depuis un HEVC 10 bits ramené en SDR ; le rendu LOGICIEL de mpv
//! prend 15 et 68 ms (`~/.cache/tentacle-test/retours-0512/x11-video/RAPPORT.md`).

use std::ffi::{CStr, c_void};

use super::egl::Current;

const GL_TEXTURE_2D: u32 = 0x0DE1;
const GL_FRAMEBUFFER: u32 = 0x8D40;
const GL_COLOR_ATTACHMENT0: u32 = 0x8CE0;
const GL_FRAMEBUFFER_COMPLETE: u32 = 0x8CD5;
const GL_RGBA8: i32 = 0x8058;
const GL_RGBA: u32 = 0x1908;
const GL_BGRA: u32 = 0x80E1;
const GL_UNSIGNED_BYTE: u32 = 0x1401;
const GL_TEXTURE_MIN_FILTER: u32 = 0x2801;
const GL_TEXTURE_MAG_FILTER: u32 = 0x2800;
const GL_LINEAR: i32 = 0x2601;
const GL_PACK_ALIGNMENT: u32 = 0x0D05;
const GL_RENDERER: u32 = 0x1F01;

/// Les fonctions d'OpenGL dont la texture se sert (résolues dans le contexte courant).
struct Gl {
    gen_framebuffers: unsafe extern "C" fn(i32, *mut u32),
    delete_framebuffers: unsafe extern "C" fn(i32, *const u32),
    bind_framebuffer: unsafe extern "C" fn(u32, u32),
    gen_textures: unsafe extern "C" fn(i32, *mut u32),
    delete_textures: unsafe extern "C" fn(i32, *const u32),
    bind_texture: unsafe extern "C" fn(u32, u32),
    tex_image_2d: unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void),
    tex_parameteri: unsafe extern "C" fn(u32, u32, i32),
    framebuffer_texture_2d: unsafe extern "C" fn(u32, u32, u32, u32, i32),
    check_framebuffer_status: unsafe extern "C" fn(u32) -> u32,
    read_pixels: unsafe extern "C" fn(i32, i32, i32, i32, u32, u32, *mut c_void),
    pixel_storei: unsafe extern "C" fn(u32, i32),
    get_string: unsafe extern "C" fn(u32) -> *const u8,
}

impl Gl {
    // Le type d'arrivée de chaque `transmute` est la signature du champ qu'il remplit.
    #[allow(clippy::missing_transmute_annotations)]
    fn load(current: &Current) -> Result<Self, String> {
        macro_rules! gl {
            ($name:literal) => {{
                let p = current
                    .proc(CStr::from_bytes_with_nul(concat!($name, "\0").as_bytes()).unwrap_or(c"?"))
                    .ok_or_else(|| format!("OpenGL sans {}", $name))?;
                // SAFETY : pointeur rendu par EGL pour ce nom exact, signature de `gl.h`.
                unsafe { std::mem::transmute::<*mut c_void, _>(p) }
            }};
        }
        Ok(Self {
            gen_framebuffers: gl!("glGenFramebuffers"),
            delete_framebuffers: gl!("glDeleteFramebuffers"),
            bind_framebuffer: gl!("glBindFramebuffer"),
            gen_textures: gl!("glGenTextures"),
            delete_textures: gl!("glDeleteTextures"),
            bind_texture: gl!("glBindTexture"),
            tex_image_2d: gl!("glTexImage2D"),
            tex_parameteri: gl!("glTexParameteri"),
            framebuffer_texture_2d: gl!("glFramebufferTexture2D"),
            check_framebuffer_status: gl!("glCheckFramebufferStatus"),
            read_pixels: gl!("glReadPixels"),
            pixel_storei: gl!("glPixelStorei"),
            get_string: gl!("glGetString"),
        })
    }
}

/// La texture et son tampon d'image ; à créer et détruire contexte COURANT (le fil de rendu).
pub(super) struct Texture {
    gl: Gl,
    fbo: u32,
    texture: u32,
    size: (u32, u32),
}

impl Texture {
    pub(super) fn create(current: &Current) -> Result<Self, String> {
        let gl = Gl::load(current)?;
        let (mut fbo, mut texture) = (0, 0);
        // SAFETY : contexte courant ; un nom de chaque.
        unsafe {
            (gl.gen_framebuffers)(1, &mut fbo);
            (gl.gen_textures)(1, &mut texture);
            (gl.pixel_storei)(GL_PACK_ALIGNMENT, 4);
        }
        Ok(Self {
            gl,
            fbo,
            texture,
            size: (0, 0),
        })
    }

    /// Le nom de la carte qui rend, d'après OpenGL (`GL_RENDERER`).
    pub(super) fn renderer(&self) -> String {
        // SAFETY : contexte courant ; chaîne statique d'OpenGL, ou nulle.
        let p = unsafe { (self.gl.get_string)(GL_RENDERER) };
        if p.is_null() {
            return String::new();
        }
        // SAFETY : chaîne C terminée, tenue par le pilote.
        unsafe { CStr::from_ptr(p.cast()) }.to_string_lossy().into_owned()
    }

    /// Le tampon d'image, à cette taille (la texture est refaite quand elle change).
    pub(super) fn target(&mut self, width: u32, height: u32) -> Option<u32> {
        if self.size != (width, height) {
            // SAFETY : contexte courant ; noms créés par `create`.
            unsafe {
                (self.gl.bind_texture)(GL_TEXTURE_2D, self.texture);
                let none = std::ptr::null();
                let (w, h) = (width as i32, height as i32);
                (self.gl.tex_image_2d)(GL_TEXTURE_2D, 0, GL_RGBA8, w, h, 0, GL_RGBA, GL_UNSIGNED_BYTE, none);
                (self.gl.tex_parameteri)(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
                (self.gl.tex_parameteri)(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
                (self.gl.bind_framebuffer)(GL_FRAMEBUFFER, self.fbo);
                (self.gl.framebuffer_texture_2d)(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, self.texture, 0);
                if (self.gl.check_framebuffer_status)(GL_FRAMEBUFFER) != GL_FRAMEBUFFER_COMPLETE {
                    self.size = (0, 0);
                    return None;
                }
            }
            self.size = (width, height);
        }
        Some(self.fbo)
    }

    /// L'image rendue, relue : `width × height × 4` octets (la lecture attend la fin du rendu).
    pub(super) fn read(&self) -> Vec<u8> {
        let (width, height) = self.size;
        let mut pixels = vec![0u8; width as usize * height as usize * 4];
        // SAFETY : contexte courant ; `pixels` couvre la texture entière (4 octets par pixel, lignes
        // alignées sur 4 : `GL_PACK_ALIGNMENT`).
        unsafe {
            (self.gl.bind_framebuffer)(GL_FRAMEBUFFER, self.fbo);
            let (w, h) = (width as i32, height as i32);
            (self.gl.read_pixels)(0, 0, w, h, GL_BGRA, GL_UNSIGNED_BYTE, pixels.as_mut_ptr().cast());
        }
        pixels
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        // SAFETY : contexte encore courant (la texture part avant lui, `worker.rs`).
        unsafe {
            (self.gl.delete_framebuffers)(1, &self.fbo);
            (self.gl.delete_textures)(1, &self.texture);
        }
    }
}
