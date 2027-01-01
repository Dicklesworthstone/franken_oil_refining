//! Where a measurement was made and with what. Every record of the program carries it.
use forl_types::{Digest32, JsonValue};

/// Everything that a measurement needs beside itself. A record without one of them is not a receipt.
pub const KEYS: [&str; 7] = [
    "host",
    "cores",
    "memory_gb",
    "wall_min",
    "toolchain",
    "closure",
    "closure_id",
];

pub struct Origin {
    pub host: String,
    pub cores: u32,
    pub memory_gb: u32,
    pub wall_min: u32,
}

/// The processor by its maker's name.
fn processor() -> Option<String> {
    if let Ok(text) = std::fs::read_to_string("/proc/cpuinfo") {
        let line = text.lines().find(|line| line.starts_with("model name"))?;
        return Some(line.split_once(':')?.1.trim().to_string());
    }
    let said = std::process::Command::new("sysctl")
        .args(["-n", "machdep.cpu.brand_string"])
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&said.stdout).trim().to_string()).filter(|name| !name.is_empty())
}

impl Origin {
    /// From what the job may use (`FORL_JOB_*`). Nothing, if that is not said.
    pub fn of_job(said: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let number = |name| said(name)?.parse::<u32>().ok().filter(|number| *number > 0);
        Some(Self {
            host: format!(
                "{}-{}, {}",
                std::env::consts::ARCH,
                std::env::consts::OS,
                processor()?
            ),
            cores: number("FORL_JOB_CORES")?,
            memory_gb: number("FORL_JOB_MEM_GB")?,
            wall_min: number("FORL_JOB_WALL_MIN")?,
        })
    }

    /// The members of a JSON object, without its braces. FORL's crates and FrankenSim's leaves are linked straight into this program, which is
    /// the direct closure of plan §59.2. BD-281 has the last word on it. Its id is the digest of the spike's lock file.
    pub fn members(&self) -> String {
        let Self {
            host,
            cores,
            memory_gb,
            wall_min,
        } = self;
        let lock = Digest32::of("forl.spike-a.closure.v1", include_bytes!("../Cargo.lock"));
        format!(
            "\"host\":{host:?},\"cores\":{cores},\"memory_gb\":{memory_gb},\"wall_min\":{wall_min},\"toolchain\":{:?},\"closure\":\"direct\",\
             \"closure_id\":\"{lock}\"",
            env!("SPIKE_TOOLCHAIN")
        )
    }
}

/// What a record lacks.
pub fn missing(record: &str) -> Vec<&'static str> {
    let Ok(record) = JsonValue::parse(record) else {
        return KEYS.to_vec();
    };
    let said = |key: &&str| {
        record
            .get(key)
            .is_some_and(|value| *value != JsonValue::Null)
    };
    KEYS.into_iter().filter(|key| !said(key)).collect()
}
