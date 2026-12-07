use super::{is_cancelled, CommandExtHidden};
use crate::models::{
    FailureStage, ProbeCapability, ProbeStatus, ProbeStepResult, TestTargetResult,
};
use crate::state::RuntimeState;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

const SCRIPT: &str = include_str!("flowseal_probe.ps1");
const TARGETS: &str = include_str!("flowseal_targets.txt");

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FlowsealTestMode {
    #[default]
    Standard,
    Dpi,
}

impl FlowsealTestMode {
    fn name(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Dpi => "dpi",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowsealTestSummary {
    pub mode: FlowsealTestMode,
    pub ok: u32,
    pub failed: u32,
    pub unsupported: u32,
    pub blocked: u32,
    pub ping_ok: u32,
    pub ping_failed: u32,
}

impl FlowsealTestSummary {
    pub(super) fn total(&self) -> u32 {
        self.ok + self.failed + self.unsupported + self.blocked
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Prepared {
    target_count: u32,
}

#[derive(Deserialize)]
struct Row {
    name: String,
    address: Option<String>,
    provider: Option<String>,
    country: Option<String>,
    #[serde(default)]
    tokens: Vec<String>,
    ping: Option<String>,
    #[serde(default)]
    lines: Vec<DpiLine>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct DpiLine {
    test_label: String,
    code: String,
    up_bytes: u64,
    down_bytes: u64,
    time: f64,
    status: String,
}

pub(super) struct Suite {
    workspace: PathBuf,
    pub(super) mode: FlowsealTestMode,
    pub(super) target_count: u32,
}

impl Suite {
    pub(super) fn prepare(
        mode: FlowsealTestMode,
        state: &Mutex<RuntimeState>,
    ) -> Result<Self, String> {
        let runtime = crate::paths::data_dir().join("runtime");
        fs::create_dir_all(&runtime).map_err(|err| err.to_string())?;
        let workspace = runtime.join(format!("flowseal-{:016x}", rand::random::<u64>()));
        fs::create_dir(&workspace).map_err(|err| err.to_string())?;
        let mut suite = Self {
            workspace,
            mode,
            target_count: 0,
        };
        fs::write(suite.workspace.join("probe.ps1"), SCRIPT).map_err(|err| err.to_string())?;
        fs::write(suite.workspace.join("targets.txt"), TARGETS).map_err(|err| err.to_string())?;
        let prepared: Prepared = suite.invoke("prepare", || is_cancelled(state))?;
        suite.target_count = prepared.target_count;
        Ok(suite)
    }

    pub(super) fn probe(
        &self,
        interrupted: impl FnMut() -> bool,
    ) -> Result<(FlowsealTestSummary, Vec<TestTargetResult>), String> {
        let rows: Vec<Row> = self.invoke("probe", interrupted)?;
        if rows.len() != self.target_count as usize {
            return Err(format!(
                "Flowseal returned {} of {} target results",
                rows.len(),
                self.target_count
            ));
        }
        Ok(summarize(self.mode, rows))
    }

    fn invoke<T: serde::de::DeserializeOwned>(
        &self,
        action: &str,
        mut interrupted: impl FnMut() -> bool,
    ) -> Result<T, String> {
        let response = self.workspace.join("response.json");
        if response.exists() {
            fs::remove_file(&response).map_err(|err| err.to_string())?;
        }
        let errors = self.workspace.join("stderr.log");
        let stderr = fs::File::create(&errors).map_err(|err| err.to_string())?;
        let mut child = Command::new("powershell.exe")
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(self.workspace.join("probe.ps1"))
            .args(["-Action", action, "-Mode", self.mode.name(), "-Workspace"])
            .arg(&self.workspace)
            .env("TEMP", &self.workspace)
            .env("TMP", &self.workspace)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(stderr)
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|err| format!("Cannot start the Flowseal test runner: {err}"))?;
        loop {
            if let Some(status) = child.try_wait().map_err(|err| err.to_string())? {
                if !status.success() || !response.is_file() {
                    let detail = fs::read(&errors)
                        .ok()
                        .map(|bytes| {
                            String::from_utf8_lossy(&bytes)
                                .chars()
                                .take(1500)
                                .collect::<String>()
                        })
                        .unwrap_or_default();
                    return Err(format!(
                        "Flowseal {action} failed ({status}): {}",
                        detail.trim()
                    ));
                }
                let json = fs::read(&response).map_err(|err| err.to_string())?;
                return serde_json::from_slice(&json)
                    .map_err(|err| format!("Invalid Flowseal report: {err}"));
            }
            if interrupted() {
                let _ = Command::new("taskkill.exe")
                    .args(["/PID", &child.id().to_string(), "/T", "/F"])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .creation_flags(0x08000000)
                    .status();
                let _ = child.kill();
                let _ = child.wait();
                return Err("Flowseal test interrupted".into());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

impl Drop for Suite {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.workspace);
    }
}

fn count(summary: &mut FlowsealTestSummary, status: &str) -> ProbeStatus {
    match status {
        "OK" => {
            summary.ok += 1;
            ProbeStatus::Passed
        }
        "UNSUP" | "UNSUPPORTED" => {
            summary.unsupported += 1;
            ProbeStatus::Inconclusive
        }
        "LIKELY_BLOCKED" => {
            summary.blocked += 1;
            ProbeStatus::Failed
        }
        "SSL" | "ERROR" | "FAIL" => {
            summary.failed += 1;
            ProbeStatus::Failed
        }
        _ => ProbeStatus::Inconclusive,
    }
}

fn summarize(
    mode: FlowsealTestMode,
    rows: Vec<Row>,
) -> (FlowsealTestSummary, Vec<TestTargetResult>) {
    let mut summary = FlowsealTestSummary {
        mode,
        ..Default::default()
    };
    let targets = rows
        .into_iter()
        .map(|row| {
            let mut steps = Vec::new();
            for token in row.tokens {
                if let Some((protocol, code)) = token.trim().split_once(':') {
                    steps.push(ProbeStepResult {
                        stage: FailureStage::Http,
                        status: count(&mut summary, code),
                        latency_ms: None,
                        detail: format!("{protocol}: {code}"),
                    });
                }
            }
            for line in row.lines {
                steps.push(ProbeStepResult {
                    stage: FailureStage::Http,
                    status: count(&mut summary, &line.status),
                    latency_ms: (line.time >= 0.0).then(|| (line.time * 1000.0).round() as u128),
                    detail: format!(
                        "{}: {} · HTTP {} · ↑ {} B · ↓ {} B",
                        line.test_label, line.status, line.code, line.up_bytes, line.down_bytes
                    ),
                });
            }
            if let Some(ping) = row.ping {
                let passed = ping != "n/a" && ping != "Timeout";
                if passed {
                    summary.ping_ok += 1;
                } else {
                    summary.ping_failed += 1;
                }
                steps.push(ProbeStepResult {
                    stage: FailureStage::Tcp,
                    status: if passed {
                        ProbeStatus::Passed
                    } else {
                        ProbeStatus::Failed
                    },
                    latency_ms: None,
                    detail: format!("Ping: {ping}"),
                });
            }
            let status = if steps.iter().any(|step| step.status == ProbeStatus::Failed) {
                ProbeStatus::Failed
            } else if steps.iter().any(|step| step.status == ProbeStatus::Passed) {
                ProbeStatus::Passed
            } else {
                ProbeStatus::Inconclusive
            };
            let service = row.provider.map_or_else(
                || "Flowseal".into(),
                |provider| {
                    format!("{} {provider}", row.country.unwrap_or_default())
                        .trim()
                        .to_string()
                },
            );
            TestTargetResult {
                target_id: row.name.clone(),
                label: row.name,
                service,
                url: row.address.unwrap_or_default(),
                ok: status == ProbeStatus::Passed,
                probe_status: status,
                capability: ProbeCapability::Transport,
                steps,
                ..Default::default()
            }
        })
        .collect();
    (summary, targets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_counts_tls_errors_and_ping_separately() {
        let rows = serde_json::from_str(
            r#"[
            {"name":"Redirector","address":"https://redirector.googlevideo.com",
             "tokens":["HTTP:UNSUP","TLS1.2:OK   ","TLS1.3:OK"],"ping":"70 ms"},
            {"name":"Web","tokens":["HTTP:SSL","TLS1.2:ERROR","TLS1.3:OK"],"ping":"Timeout"},
            {"name":"Dns","tokens":[],"ping":"44 ms"}
        ]"#,
        )
        .unwrap();
        let (summary, targets) = summarize(FlowsealTestMode::Standard, rows);
        assert_eq!((summary.ok, summary.failed, summary.unsupported), (3, 2, 1));
        assert_eq!(
            (summary.total(), summary.ping_ok, summary.ping_failed),
            (6, 2, 1)
        );
        assert_eq!(targets[0].steps[0].detail, "HTTP: UNSUP");
    }

    #[test]
    fn dpi_accepts_error_statuses_if_curl_succeeds_and_separates_freezes() {
        let rows = serde_json::from_str(r#"[
          {"name":"A","provider":"Example","country":"ZZ","lines":[
           {"TestLabel":"HTTP","Code":"403","UpBytes":65536,"DownBytes":86,"Time":0.2,"Status":"OK"},
           {"TestLabel":"TLS1.2","Code":"000","UpBytes":65536,"DownBytes":0,"Time":5.01,"Status":"LIKELY_BLOCKED"},
           {"TestLabel":"TLS1.3","Code":"000","UpBytes":0,"DownBytes":0,"Time":3.01,"Status":"FAIL"}
          ]}
        ]"#).unwrap();
        let (summary, targets) = summarize(FlowsealTestMode::Dpi, rows);
        assert_eq!(
            (summary.ok, summary.failed, summary.blocked, summary.total()),
            (1, 1, 1, 3)
        );
        assert_eq!(targets[0].steps[0].status, ProbeStatus::Passed);
        assert!(targets[0].steps[1].detail.contains("LIKELY_BLOCKED"));
    }
}
