//! Resource pressure signals used to decide when background work may run.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Resources {
    pub cpus: u32,
    /// 1-minute load average as a percentage of the CPU count. `None` when the platform has
    /// no such measure.
    pub load_percent: Option<u32>,
    pub memory_total: u64,
    pub memory_available: u64,
    /// `None` when there is no battery or its state cannot be read.
    pub on_battery: Option<bool>,
    /// Resident memory of this process.
    pub self_rss: u64,
}

pub fn sample() -> Resources {
    let cpus = std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(1);
    let mut r = imp::sample(cpus);
    r.cpus = cpus;
    r
}

#[cfg(target_os = "linux")]
mod imp {
    use super::Resources;

    pub fn parse_meminfo(text: &str, key: &str) -> u64 {
        text.lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix(':'))
            .and_then(|v| v.split_whitespace().next()?.parse::<u64>().ok())
            .map(|kib| kib * 1024)
            .unwrap_or(0)
    }

    fn on_battery() -> Option<bool> {
        let mut has_battery = false;
        let mut discharging = false;
        let mut mains_online = false;
        for entry in std::fs::read_dir("/sys/class/power_supply").ok()?.flatten() {
            let p = entry.path();
            let read = |f: &str| std::fs::read_to_string(p.join(f)).map(|s| s.trim().to_string()).unwrap_or_default();
            match read("type").as_str() {
                // Peripheral batteries (mice, headsets) report a `scope` of Device.
                "Battery" if read("scope") != "Device" => {
                    has_battery = true;
                    discharging |= read("status") == "Discharging";
                }
                "Mains" | "USB" => mains_online |= read("online") == "1",
                _ => {}
            }
        }
        has_battery.then_some(discharging && !mains_online)
    }

    pub fn sample(cpus: u32) -> Resources {
        let load = std::fs::read_to_string("/proc/loadavg")
            .ok()
            .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
            .map(|l| (l * 100.0 / cpus.max(1) as f64) as u32);
        let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
        let rss_pages = std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split_whitespace().nth(1)?.parse::<u64>().ok()).unwrap_or(0);
        Resources {
            cpus,
            load_percent: load,
            memory_total: parse_meminfo(&meminfo, "MemTotal"),
            memory_available: parse_meminfo(&meminfo, "MemAvailable"),
            on_battery: on_battery(),
            self_rss: rss_pages * 4096,
        }
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn parses_meminfo() {
            let text = "MemTotal:       32000000 kB\nMemFree:         100 kB\nMemAvailable:   16000000 kB\n";
            assert_eq!(super::parse_meminfo(text, "MemAvailable"), 16000000 * 1024);
            assert_eq!(super::parse_meminfo(text, "Missing"), 0);
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod imp {
    use super::Resources;

    #[cfg(target_os = "macos")]
    fn on_battery() -> Option<bool> {
        let out = std::process::Command::new("pmset").args(["-g", "batt"]).output().ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        if !text.contains("InternalBattery") {
            return None;
        }
        Some(text.contains("Battery Power"))
    }

    #[cfg(windows)]
    fn on_battery() -> Option<bool> {
        use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        // SAFETY: a plain C structure of integers, for which all-zero bytes are a valid value.
        let mut status: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        // SAFETY: `status` is a valid, writable structure of the expected size.
        if unsafe { GetSystemPowerStatus(&mut status) } == 0 || status.BatteryFlag == 128 || status.ACLineStatus == 255 {
            return None;
        }
        Some(status.ACLineStatus == 0)
    }

    #[cfg(not(any(target_os = "macos", windows)))]
    fn on_battery() -> Option<bool> {
        None
    }

    pub fn sample(cpus: u32) -> Resources {
        let mut sys = sysinfo::System::new();
        sys.refresh_memory();
        let load = if cfg!(windows) { None } else { Some((sysinfo::System::load_average().one * 100.0 / cpus.max(1) as f64) as u32) };
        let self_rss = sysinfo::get_current_pid()
            .ok()
            .and_then(|pid| {
                sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
                sys.process(pid).map(|p| p.memory())
            })
            .unwrap_or(0);
        Resources {
            cpus,
            load_percent: load,
            memory_total: sys.total_memory(),
            memory_available: sys.available_memory(),
            on_battery: on_battery(),
            self_rss,
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn samples_something_plausible() {
        let r = super::sample();
        assert!(r.cpus >= 1);
        assert!(r.memory_total > 0);
        assert!(r.memory_available <= r.memory_total);
        assert!(r.self_rss > 0);
    }
}
