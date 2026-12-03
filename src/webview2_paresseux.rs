//! WebView2Loader.dll est rangée dans Outils.exe et chargée seulement quand le navigateur s'ouvre.
//! Sans ça, l'exe (compilé avec MinGW) refuse de démarrer si la DLL n'est pas posée à côté.
//! Astuce : on fournit nous-mêmes la fonction (et son pointeur `__imp_…`) que l'éditeur de liens chercherait dans la DLL.
#![allow(non_snake_case, non_upper_case_globals)]
use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::sync::OnceLock;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

type Creer = unsafe extern "system" fn(*const u16, *const u16, *mut c_void, *mut c_void) -> i32;

#[no_mangle]
#[used]
static __imp_CreateCoreWebView2EnvironmentWithOptions: Creer = CreateCoreWebView2EnvironmentWithOptions;

const DLL: &[u8] = include_bytes!("WebView2Loader.dll");

#[no_mangle]
unsafe extern "system" fn CreateCoreWebView2EnvironmentWithOptions(a: *const u16, b: *const u16, c: *mut c_void, d: *mut c_void) -> i32 {
    static F: OnceLock<Option<Creer>> = OnceLock::new();
    match F.get_or_init(charger) {
        Some(f) => f(a, b, c, d),
        None => 0x8000_4005u32 as i32, // E_FAIL : le navigateur affiche une erreur au lieu de planter
    }
}

fn charger() -> Option<Creer> {
    let dossier = crate::dependances::dossier();
    std::fs::create_dir_all(&dossier).ok()?;
    let chemin = dossier.join("WebView2Loader.dll");
    if std::fs::read(&chemin).ok().as_deref() != Some(DLL) {
        std::fs::write(&chemin, DLL).ok()?;
    }
    let large: Vec<u16> = chemin.as_os_str().encode_wide().chain([0]).collect();
    unsafe {
        let m = LoadLibraryW(large.as_ptr());
        if m.is_null() {
            return None;
        }
        let f = GetProcAddress(m, c"CreateCoreWebView2EnvironmentWithOptions".as_ptr().cast())?;
        Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, Creer>(f))
    }
}
