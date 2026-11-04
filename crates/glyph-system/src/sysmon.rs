//! Real CPU / memory sampling for the desktop widget engine.
//!
//! Everything here reads `/proc` directly — no subprocesses, no polling
//! threads, no synthetic values. The widget owns a [`Monitor`] and calls
//! [`Monitor::sample`] on the GTK main thread once per second; the read is a
//! few kilobytes and never blocks on D-Bus or device I/O.

use std::fs;

/// One `/proc/stat` CPU line, reduced to the counters needed for a busy %.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CpuTimes {
    pub user: u64,
    pub nice: u64,
    pub system: u64,
    pub idle: u64,
    pub iowait: u64,
    pub irq: u64,
    pub softirq: u64,
    pub steal: u64,
}

impl CpuTimes {
    /// Total jiffies accounted on the line.
    pub fn total(&self) -> u64 {
        self.user
            + self.nice
            + self.system
            + self.idle
            + self.iowait
            + self.irq
            + self.softirq
            + self.steal
    }

    /// Jiffies the CPU spent not doing work.
    pub fn idle_total(&self) -> u64 {
        self.idle + self.iowait
    }
}

/// Parse the aggregate `cpu` line from `/proc/stat`.
pub fn parse_cpu_times(text: &str) -> Option<CpuTimes> {
    let line = text.lines().find(|l| l.starts_with("cpu "))?;
    let mut fields = line.split_whitespace().skip(1);
    let mut next = || fields.next().and_then(|v| v.parse::<u64>().ok());
    Some(CpuTimes {
        user: next()?,
        nice: next()?,
        system: next()?,
        idle: next()?,
        iowait: next()?,
        irq: next()?,
        softirq: next()?,
        steal: next().unwrap_or(0),
    })
}

/// Busy percentage between two counter snapshots.
pub fn cpu_percent(previous: CpuTimes, current: CpuTimes) -> f32 {
    let total = current.total().saturating_sub(previous.total());
    if total == 0 {
        return 0.0;
    }
    let idle = current
        .idle_total()
        .saturating_sub(previous.idle_total())
        .min(total);
    ((total - idle) as f32 / total as f32 * 100.0).clamp(0.0, 100.0)
}

/// The two memory counters that matter for a honest "used" readout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MemInfo {
    /// `MemTotal` in kB.
    pub total_kb: u64,
    /// `MemAvailable` in kB.
    pub available_kb: u64,
}

impl MemInfo {
    pub fn used_kb(&self) -> u64 {
        self.total_kb.saturating_sub(self.available_kb)
    }

    pub fn used_percent(&self) -> f32 {
        if self.total_kb == 0 {
            0.0
        } else {
            (self.used_kb() as f32 / self.total_kb as f32 * 100.0).clamp(0.0, 100.0)
        }
    }
}

/// Parse `/proc/meminfo` (only `MemTotal` and `MemAvailable` are required).
pub fn parse_meminfo(text: &str) -> MemInfo {
    let mut info = MemInfo::default();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            info.total_kb = parse_kb(rest);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            info.available_kb = parse_kb(rest);
        }
    }
    info
}

fn parse_kb(value: &str) -> u64 {
    value
        .trim()
        .trim_end_matches(" kB")
        .trim()
        .parse::<u64>()
        .unwrap_or(0)
}

/// One coherent widget readout.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sample {
    pub cpu_percent: f32,
    /// False on the very first sample (no previous counters yet).
    pub cpu_ready: bool,
    pub mem_percent: f32,
    pub mem_used_kb: u64,
    pub mem_total_kb: u64,
    pub load1: f32,
}

/// Stateful sampler. Keep one per widget surface; it stores only the last CPU
/// counters, so it is cheap to clone and safe to rebuild.
#[derive(Debug, Default)]
pub struct Monitor {
    previous_cpu: Option<CpuTimes>,
}

impl Monitor {
    pub fn new() -> Self {
        Self::default()
    }

    /// Read `/proc` and produce a delta-based CPU %, memory usage and load1.
    pub fn sample(&mut self) -> Sample {
        let current = fs::read_to_string("/proc/stat")
            .ok()
            .and_then(|text| parse_cpu_times(&text));
        let (cpu_percent, cpu_ready) = match (self.previous_cpu, current) {
            (Some(previous), Some(current)) => (cpu_percent(previous, current), true),
            _ => (0.0, false),
        };
        if let Some(current) = current {
            self.previous_cpu = Some(current);
        }

        let mem = fs::read_to_string("/proc/meminfo")
            .map(|text| parse_meminfo(&text))
            .unwrap_or_default();
        let load1 = fs::read_to_string("/proc/loadavg")
            .ok()
            .and_then(|text| text.split_whitespace().next()?.parse::<f32>().ok())
            .unwrap_or(0.0);

        Sample {
            cpu_percent,
            cpu_ready,
            mem_percent: mem.used_percent(),
            mem_used_kb: mem.used_kb(),
            mem_total_kb: mem.total_kb,
            load1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STAT_A: &str = "\
cpu  120 0 80 700 20 10 5 0 0 0
cpu0 60 0 40 350 10 5 2 0 0 0
";
    const STAT_B: &str = "\
cpu  200 0 120 760 20 10 5 0 0 0
";

    #[test]
    fn parses_synthetic_proc_stat() {
        let a = parse_cpu_times(STAT_A).expect("cpu line");
        assert_eq!(a.user, 120);
        assert_eq!(a.idle, 700);
        assert_eq!(a.iowait, 20);
        assert_eq!(a.total(), 935);
    }

    #[test]
    fn computes_busy_delta() {
        let a = parse_cpu_times(STAT_A).unwrap();
        let b = parse_cpu_times(STAT_B).unwrap();
        // Delta: total 180, idle 60 -> 66.67% busy.
        assert!((cpu_percent(a, b) - 66.6667).abs() < 0.01);
    }

    #[test]
    fn parses_meminfo_and_ignores_missing_available() {
        let info = parse_meminfo(
            "MemTotal:       16384000 kB\nMemFree:  1000 kB\nMemAvailable:    4096000 kB\n",
        );
        assert_eq!(info.total_kb, 16_384_000);
        assert_eq!(info.available_kb, 4_096_000);
        assert_eq!(info.used_kb(), 12_288_000);
        assert!((info.used_percent() - 75.0).abs() < 0.01);

        let partial = parse_meminfo("MemTotal: 1000 kB\n");
        assert_eq!(partial.available_kb, 0);
        assert!((partial.used_percent() - 100.0).abs() < 0.01);
    }

    #[test]
    fn first_sample_is_marked_not_ready() {
        let mut m = Monitor::new();
        let s = m.sample();
        assert!(!s.cpu_ready);
        assert_eq!(s.cpu_percent, 0.0);
    }
}
