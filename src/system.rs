//! Linux counters excerpted from Libre Panel v1.0.0, rust/app/src/system.rs.
use indexmap::IndexMap;

fn file(path: &str) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// The processor's busy time and whole time since the computer started, in the kernel's
/// ticks (psutil's cpu_times: the guests' time is in the users' already).
pub fn cpu_times() -> Option<(f64, f64)> {
    let stat = file("/proc/stat")?;
    let fields: Vec<f64> = stat
        .lines()
        .next()?
        .split_whitespace()
        .skip(1)
        .filter_map(|field| field.parse().ok())
        .collect();
    if fields.len() < 4 {
        return None;
    }
    let whole: f64 = fields.iter().take(8).sum();
    let idle = fields[3] + fields.get(4).copied().unwrap_or(0.0);
    Some((whole - idle, whole))
}

/// /proc/meminfo's numbers by name, in bytes.
pub fn meminfo() -> IndexMap<String, f64> {
    file("/proc/meminfo")
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let (name, rest) = line.split_once(':')?;
            let kb: f64 = rest.split_whitespace().next()?.parse().ok()?;
            Some((name.to_string(), kb * 1024.0))
        })
        .collect()
}

/// How long the computer runs, in seconds.
pub fn uptime() -> Option<f64> {
    file("/proc/uptime")?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}
