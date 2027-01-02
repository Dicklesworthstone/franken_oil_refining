//! The real [`Outside`]: one run of the machine's `curl` for each request. FORL links no HTTP or TLS crate for this.
//!
//! The address goes to curl through its standard input, because everybody on a machine can read the words of a running
//! command, and the address may hold a key. The user's own `.curlrc` is not read.

use crate::fetch::{Answer, Outside, Request};
use forl_src::UtcInstant;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const STATUS: &str = "forl-status ";

#[derive(Debug)]
pub struct Curl {
    began: Instant,
}

impl Curl {
    #[must_use]
    pub fn new() -> Self {
        Self {
            began: Instant::now(),
        }
    }
}

impl Default for Curl {
    fn default() -> Self {
        Self::new()
    }
}

/// What curl reads. `fetch` has refused every address with a quote or a backslash in it.
fn orders(request: &Request<'_>) -> String {
    format!(
        "url = \"{}\"\nsilent\ngloboff\nproto = \"=http,https\"\nmax-time = {}\nmax-filesize = {}\nuser-agent = \"forl-ingest\"\nwrite-out = \"%{{stderr}}{STATUS}%{{http_code}}\\n\"\n",
        request.address, request.max_seconds, request.max_bytes
    )
}

impl Outside for Curl {
    fn get(&mut self, request: &Request<'_>) -> Result<Answer, String> {
        let broken = |error: std::io::Error| format!("curl does not run: {error}");
        let mut curl = Command::new("curl")
            .args(["--disable", "--config", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(broken)?;
        // Dropping the pipe ends curl's input. A curl that has ended already says so itself below.
        let told = curl
            .stdin
            .take()
            .map(|mut pipe| pipe.write_all(orders(request).as_bytes()));
        let mut body = Vec::new();
        if let Some(pipe) = curl.stdout.take() {
            let limit = request.max_bytes.saturating_add(1);
            pipe.take(limit).read_to_end(&mut body).map_err(broken)?;
        }
        let long = body.len() as u64 > request.max_bytes;
        if long {
            curl.kill().map_err(broken)?;
        }
        let ended = curl.wait_with_output().map_err(broken)?;
        if long || ended.status.code() == Some(63) {
            return Err(format!("more than {} bytes", request.max_bytes));
        }
        if !ended.status.success() {
            // Its own words can repeat the address. The number says enough: 6 no such host, 7 no connection, 28 too slow.
            return Err(match ended.status.code() {
                Some(code) => format!("curl ends with {code}"),
                None => "curl was stopped".into(),
            });
        }
        told.transpose().map_err(broken)?;
        let words = String::from_utf8_lossy(&ended.stderr);
        let status = words
            .lines()
            .find_map(|line| line.strip_prefix(STATUS)?.parse().ok())
            .filter(|status| *status >= 100)
            .ok_or("curl names no status")?;
        Ok(Answer { status, body })
    }

    fn now(&mut self) -> UtcInstant {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        UtcInstant(i64::try_from(since.as_nanos()).unwrap_or(i64::MAX))
    }

    fn elapsed_ns(&mut self) -> u64 {
        u64::try_from(self.began.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }

    fn pause(&mut self, seconds: u32) {
        std::thread::sleep(Duration::from_secs(seconds.into()));
    }
}
