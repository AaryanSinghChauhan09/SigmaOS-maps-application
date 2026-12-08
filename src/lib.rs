//! SigmaOS-maps-application — geospatial data & location-services
//! inventory for a maps application, inspired by GeoClue2,
//! tzdata, and OSM tile-stack conventions.
//!
//! Reports: GeoClue service presence, timezone database coverage,
//! locale region, and offline map-data roots.

use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct GeoStack {
    pub geoclue_dbus: bool,               // org.freedesktop.GeoClue2 on bus
    pub tzdata: usize,                    // zone files under /usr/share/zoneinfo
    pub tz_etc_localtime: Option<String>, // readlink target
    pub locale_region: Option<String>,    // from LC_ALL/LANG
    pub map_data_dirs: Vec<String>,       // existing osm/tiles dirs
    pub geoip_db: Option<String>,         // GeoLite2/geoip db presence
}

/// Count zoneinfo files (regular files, recursive-ish top dirs too).
pub fn count_zones(root: &Path) -> usize {
    let mut n = 0;
    let base = root.join("usr/share/zoneinfo");
    let Ok(rd) = std::fs::read_dir(&base) else {
        return 0;
    };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if name == "posix" || name == "right" {
            continue;
        } // dup trees
        if p.is_dir() {
            if let Ok(sub) = std::fs::read_dir(&p) {
                n += sub.flatten().filter(|s| s.path().is_file()).count();
            }
        } else if p.is_file() && !name.starts_with('.') {
            n += 1;
        }
    }
    n
}

/// Derive region from a locale string (en_IN → IN, en_US.UTF-8 → US).
pub fn locale_region(loc: &str) -> Option<String> {
    let loc = loc.split(['.', '@']).next().unwrap_or(loc);
    let parts: Vec<&str> = loc.split(['_', '-']).collect();
    if parts.len() >= 2 && parts[1].len() == 2 && parts[1].chars().all(|c| c.is_ascii_uppercase()) {
        Some(parts[1].to_string())
    } else {
        None
    }
}

/// Probe the live system.
pub fn probe(geoclue_running: bool, root: &Path) -> GeoStack {
    let tz_etc = std::fs::read_link(root.join("etc/localtime"))
        .ok()
        .map(|p| p.to_string_lossy().to_string())
        .or_else(|| {
            std::fs::read_to_string(root.join("etc/timezone"))
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        });
    let locale = std::env::var("LC_ALL")
        .ok()
        .or_else(|| std::env::var("LANG").ok())
        .unwrap_or_default();
    let mut map_dirs = Vec::new();
    for d in [
        "/usr/share/osm",
        "/var/lib/osm",
        "/usr/share/maps",
        "/opt/osm",
        "/srv/tiles",
    ] {
        if root.join(d.trim_start_matches('/')).is_dir() {
            map_dirs.push(d.to_string());
        }
    }
    let geoip = [
        "/usr/share/GeoIP/GeoLite2-City.mmdb",
        "/var/lib/geoip/GeoLite2-City.mmdb",
        "/usr/share/GeoIP/city.mmdb",
    ]
    .iter()
    .find(|p| root.join(p.trim_start_matches('/')).exists())
    .map(|s| s.to_string());
    GeoStack {
        geoclue_dbus: geoclue_running,
        tzdata: count_zones(root),
        tz_etc_localtime: tz_etc,
        locale_region: locale_region(&locale),
        map_data_dirs: map_dirs,
        geoip_db: geoip,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn region_parse() {
        assert_eq!(locale_region("en_IN.UTF-8"), Some("IN".into()));
        assert_eq!(locale_region("de_DE@euro"), Some("DE".into()));
        assert_eq!(locale_region("C"), None);
        assert_eq!(locale_region("en"), None);
    }

    #[test]
    fn counts_zones() {
        let r = std::env::temp_dir().join("maps-zones");
        fs::create_dir_all(r.join("usr/share/zoneinfo/Europe")).unwrap();
        fs::write(r.join("usr/share/zoneinfo/UTC"), "").unwrap();
        fs::write(r.join("usr/share/zoneinfo/Europe/Paris"), "").unwrap();
        fs::write(r.join("usr/share/zoneinfo/.hidden"), "").unwrap();
        assert_eq!(count_zones(&r), 2);
        fs::remove_dir_all(&r).ok();
    }
}
