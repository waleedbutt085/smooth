//! Which Windows this is, and what Smooth can ask of it. No OS calls live here:
//! the shell reads the build number and asks these functions.

/// Windows 10, first public build.
pub const WIN10: u32 = 10240;
/// Windows 10 1809: media controls, and the oldest build this port still tries.
pub const MIN_BUILD: u32 = 17763;
/// Windows 10 22H2, the Windows 10 build this fork is written for.
pub const WIN10_22H2: u32 = 19045;
/// Windows 11.
pub const WIN11: u32 = 22000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Older,
    Win10,
    Win11,
}

pub fn family(build: u32) -> Family {
    if build >= WIN11 {
        Family::Win11
    } else if build >= WIN10 {
        Family::Win10
    } else {
        Family::Older
    }
}

pub fn win11(build: u32) -> bool {
    family(build) == Family::Win11
}

/// Live host-backdrop blur is a Windows 11 compositor feature.
pub fn live_glass(build: u32) -> bool {
    win11(build)
}

/// Builds below this lack APIs Smooth already uses on Windows 10 22H2.
pub fn supported(build: u32) -> bool {
    build >= MIN_BUILD
}

pub fn name(build: u32) -> &'static str {
    match family(build) {
        Family::Win11 => "Windows 11",
        Family::Win10 => "Windows 10",
        Family::Older => "Windows",
    }
}

/// Ready-made glass: background and tint together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Clear,
    Frosted,
    Solid,
}

impl Preset {
    pub const ALL: &'static [Preset] = &[Preset::Clear, Preset::Frosted, Preset::Solid];

    /// `live` is whether this PC can blur what is behind the bar.
    pub fn glass(self, live: bool) -> crate::config::Glass {
        match self {
            Preset::Clear if live => crate::config::Glass::Live,
            Preset::Clear | Preset::Frosted => crate::config::Glass::Wallpaper,
            Preset::Solid => crate::config::Glass::Solid,
        }
    }
    pub fn tint(self) -> f32 {
        match self {
            Preset::Clear => 0.42,
            Preset::Frosted => 0.72,
            Preset::Solid => 0.90,
        }
    }
    /// The preset that matches these settings, if any.
    pub fn of(glass: crate::config::Glass, tint: f32, live: bool) -> Option<Preset> {
        Self::ALL.iter().copied().find(|p| p.glass(live) == glass && (p.tint() - tint).abs() < 0.02)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Glass;

    #[test]
    fn builds_sort_into_families() {
        assert_eq!(family(9600), Family::Older);
        assert_eq!(family(WIN10_22H2), Family::Win10);
        assert_eq!(family(WIN11), Family::Win11);
        assert!(!live_glass(WIN10_22H2));
        assert!(live_glass(WIN11));
        assert!(supported(WIN10_22H2));
        assert!(!supported(17134));
        assert_eq!(name(19045), "Windows 10");
        assert_eq!(name(22621), "Windows 11");
    }

    #[test]
    fn presets_pick_wallpaper_when_live_blur_is_missing() {
        assert_eq!(Preset::Clear.glass(true), Glass::Live);
        assert_eq!(Preset::Clear.glass(false), Glass::Wallpaper);
        assert_eq!(Preset::Frosted.glass(true), Glass::Wallpaper);
        assert_eq!(Preset::of(Glass::Wallpaper, 0.42, false), Some(Preset::Clear));
        assert_eq!(Preset::of(Glass::Live, 0.42, true), Some(Preset::Clear));
        assert_eq!(Preset::of(Glass::Solid, 0.90, false), Some(Preset::Solid));
        assert_eq!(Preset::of(Glass::Wallpaper, 0.62, false), None);
    }
}
