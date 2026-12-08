use maps_application::*;
use std::path::Path;
use std::process::Command;

fn main() {
    let geo = Command::new("busctl")
        .args(["--user"])
        .arg("list")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("GeoClue2"))
        .unwrap_or(false)
        || Command::new("pgrep")
            .arg("-f")
            .arg("geoclue")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
    let s = probe(geo, Path::new("/"));
    println!("geoclue2: {}", s.geoclue_dbus);
    println!("tzdata zones: {}", s.tzdata);
    println!("localtime: {:?}", s.tz_etc_localtime);
    println!("locale region: {:?}", s.locale_region);
    println!("map data dirs: {:?}", s.map_data_dirs);
    println!("geoip db: {:?}", s.geoip_db);
    let ready = s.geoclue_dbus && s.tzdata > 100;
    println!("maps-ready: {}", if ready { "yes" } else { "partial" });
}
