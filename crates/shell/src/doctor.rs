//! `smooth --doctor` / `--compat`: what this PC is, and what Smooth can use on it.
use smooth_compose::Gfx;
use smooth_core::compat;
use smooth_platform::{taskbar, util};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, LoadLibraryW};
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_SINGLETHREADED};

pub fn run() {
    let os = util::os();
    let family = compat::name(os.build);
    println!("{} {}", smooth_core::APP, env!("CARGO_PKG_VERSION"));
    println!("{}", os.label());
    println!("family          {family}");
    println!("supported       {}", yn(os.supported()));
    if os.build > 0 && os.build < compat::WIN10_22H2 && os.supported() {
        println!("note            this fork is written for Windows 10 22H2 (build {}) and Windows 11", compat::WIN10_22H2);
    }
    if !os.supported() {
        println!("note            Smooth needs Windows 10 1809 (build {}) or later, x64", compat::MIN_BUILD);
    }

    println!();
    println!("Features");
    row("compositor", compositor());
    row("live glass", os.live_glass());
    row("wallpaper glass", true);
    row("host backdrop", os.live_glass());
    let fonts = Gfx::fonts().ok();
    match &fonts {
        Some(f) => {
            println!("  {:<16} {}", "icon font", f.icon_family());
            println!("  {:<16} {}", "typeface", f.text_family());
        }
        None => {
            println!("  {:<16} {}", "icon font", if util::font_file("SegoeIcons.ttf") { "Segoe Fluent Icons" } else { "Segoe MDL2 Assets" });
            println!("  {:<16} Segoe UI", "typeface");
        }
    }
    row("media controls", os.build >= compat::MIN_BUILD);
    row("notifications", notify_db());
    row("sqlite", sqlite());
    row("taskbar hide", !taskbar::explorer_bars().is_empty());

    println!();
    println!("Taskbar");
    println!("  explorer bars    {}", taskbar::explorer_bars().len());
    println!("  hidden by Smooth {}", yn(taskbar::hidden()));
    println!("  restore note     {}", if taskbar::hidden() { "present" } else { "none" });

    println!();
    println!("Safe test:  smooth --try");
    println!("If the taskbar is missing:  smooth --restore");

    if !os.supported() {
        std::process::exit(1);
    }
}

fn yn(v: bool) -> &'static str {
    if v {
        "yes"
    } else {
        "no"
    }
}
fn row(name: &str, ok: bool) {
    println!("  {name:<16} {}", yn(ok));
}

fn compositor() -> bool {
    unsafe {
        let _ = RoInitialize(RO_INIT_SINGLETHREADED);
        windows::UI::Composition::Compositor::new().is_ok()
    }
}
fn notify_db() -> bool {
    std::env::var_os("LOCALAPPDATA").is_some_and(|d| std::path::Path::new(&d).join(r"Microsoft\Windows\Notifications\wpndatabase.db").is_file())
}
fn sqlite() -> bool {
    unsafe { GetModuleHandleW(windows::core::w!("winsqlite3.dll")).is_ok() || LoadLibraryW(windows::core::w!("winsqlite3.dll")).is_ok() }
}
