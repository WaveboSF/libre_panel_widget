//! One background reader for all views. Missing samples break the traces.
use std::time::{Duration, Instant};
use sysinfo::Networks;

#[path = "system.rs"]
mod system;

pub const PERIOD: Duration = Duration::from_secs(1);

#[derive(Default, Debug, Clone)]
pub struct Sample {
    pub load: [Option<f64>; 2],
    pub temp: [Option<f64>; 2],
    pub ram_used: Option<f64>,
    pub ram_total: Option<f64>,
    pub network: [Option<f64>; 2],
    pub uptime_secs: Option<u64>,
    /// Used and total capacity of the system volume, in GiB.
    pub disk_gib: Option<(f64, f64)>,
}

pub struct Sampler {
    platform: Platform,
    network: Option<Networks>,
    last: Instant,
    disk_gib: Option<(f64, f64)>,
    next_disk_read: Instant,
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            platform: Platform::new(),
            network: Networks::new_with_refreshed_list().ok(),
            last: Instant::now(),
            disk_gib: None,
            next_disk_read: Instant::now(),
        }
    }

    pub fn read(&mut self) -> Sample {
        let mut sample = self.platform.read();
        if Instant::now() >= self.next_disk_read {
            self.disk_gib = system_disk_gib();
            self.next_disk_read = Instant::now() + Duration::from_secs(15);
        }
        sample.disk_gib = self.disk_gib;
        if let Some(network) = &mut self.network {
            network.refresh(true);
            let now = Instant::now();
            let elapsed = now.duration_since(self.last).as_secs_f64();
            self.last = now;
            let mut rates = [0.0; 2];
            for (name, data) in network.iter() {
                let name = name.to_string_lossy().to_lowercase();
                if name == "lo" || name == "lo0" || name.contains("loopback") {
                    continue;
                }
                rates[0] += data.received() as f64 / elapsed;
                rates[1] += data.transmitted() as f64 / elapsed;
                sample.network = rates.map(Some);
            }
        }
        sample
    }
}

const GIB: f64 = 1_073_741_824.0;

fn usage_gib(total: f64, free: f64) -> Option<(f64, f64)> {
    (total > 0.0 && total.is_finite() && (0.0..=total).contains(&free))
        .then(|| ((total - free) / GIB, total / GIB))
}

// Query only the system root. Enumerating mounted volumes can touch network shares.
fn system_disk_gib() -> Option<(f64, f64)> {
    let mut stat = std::mem::MaybeUninit::zeroed();
    // SAFETY: The literal is NUL-terminated. statvfs initializes the output on success.
    let stat = unsafe {
        if libc::statvfs(c"/".as_ptr(), stat.as_mut_ptr()) != 0 {
            return None;
        }
        stat.assume_init()
    };
    let block = stat.f_frsize as f64;
    usage_gib(stat.f_blocks as f64 * block, stat.f_bfree as f64 * block)
}

#[test]
fn disk_usage_requires_consistent_capacity() {
    assert_eq!(usage_gib(8.0 * GIB, 2.5 * GIB), Some((5.5, 8.0)));
    assert_eq!(usage_gib(GIB, 0.0), Some((1.0, 1.0)));
    assert_eq!(usage_gib(0.0, 0.0), None);
    assert_eq!(usage_gib(GIB, 2.0 * GIB), None);
}

struct Platform {
    cpu: Option<(f64, f64)>,
    #[cfg(target_os = "linux")]
    chips: lp_sensors::linux::LinuxSource,
}

impl Platform {
    fn new() -> Self {
        use lp_sensors::service::Wanted;
        let wanted = Wanted::default();
        wanted.set(["cpu.temp", "gpu.temp", "gpu.load"].map(str::to_owned));
        Self {
            cpu: system::cpu_times(),
            #[cfg(target_os = "linux")]
            chips: lp_sensors::linux::LinuxSource::new("", "auto", wanted),
        }
    }

    fn read(&mut self) -> Sample {
        #[cfg(target_os = "linux")]
        let chips = self.chips.read();
        let value = |key: &str| chips.get(key)?.value.to_f64().filter(|x| x.is_finite());
        let temperature = |key: &str| celsius(value(key)?, &chips.get(key)?.unit);
        let cpu_temp = temperature("cpu.temp");
        let gpu_load = value("gpu.load").map(|v| v.clamp(0., 100.));
        let gpu_temp = temperature("gpu.temp");
        let cpu = system::cpu_times();
        let load = cpu
            .zip(self.cpu)
            .and_then(|((used, total), (old_used, old_total))| {
                (total > old_total && used >= old_used)
                    .then(|| ((used - old_used) * 100.0 / (total - old_total)).min(100.0))
            });
        self.cpu = cpu;
        let mem = system::meminfo();
        let total = mem.get("MemTotal").copied().filter(|n| *n > 0.0);
        Sample {
            load: [load, gpu_load],
            uptime_secs: system::uptime()
                .filter(|s| s.is_finite() && *s >= 0.0)
                .map(|s| s as u64),
            temp: [cpu_temp, gpu_temp],
            ram_used: total
                .zip(mem.get("MemAvailable"))
                .map(|(t, free)| (t - free) / GIB),
            ram_total: total.map(|t| t / GIB),
            ..Default::default()
        }
    }
}

fn celsius(value: f64, unit: &str) -> Option<f64> {
    let c = match unit.trim() {
        "°C" | "C" | "℃" => value,
        "°F" | "F" | "℉" => (value - 32.) / 1.8,
        _ => return None,
    };
    (c.is_finite() && c > 0. && c <= 150.).then_some(c)
}

#[test]
fn temperatures_need_a_supported_unit_and_a_valid_value() {
    assert_eq!(celsius(104., "°F"), Some(40.));
    assert_eq!(celsius(52., "°C"), Some(52.));
    assert_eq!(celsius(0., "°C"), None);
    assert_eq!(celsius(55., "%"), None);
    assert_eq!(celsius(f64::NAN, "°C"), None);
}
