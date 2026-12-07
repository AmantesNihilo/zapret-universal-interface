use crate::models::ZapretEngine;
use crate::{json_storage, paths};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const CLASSIC_VERSION: &str = "1.10.4";
pub const ZAPRET2_VERSION: &str = "2.0.0";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FlowsealSettings {
    pub classic: FlowsealOptions,
    pub zapret2: FlowsealOptions,
}

impl FlowsealSettings {
    pub fn for_engine(&self, engine: ZapretEngine) -> &FlowsealOptions {
        match engine {
            ZapretEngine::Classic => &self.classic,
            ZapretEngine::Zapret2 => &self.zapret2,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        for engine in [ZapretEngine::Classic, ZapretEngine::Zapret2] {
            self.for_engine(engine).validate(&resource_dir(engine))?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FlowsealOptions {
    pub game_filter: GameFilter,
    pub tcp_ports: String,
    pub udp_ports: String,
    pub ip_set: IpSet,
    pub youtube_ws: YoutubeWs,
    pub discord_fake: String,
    pub game_fake: String,
}

impl Default for FlowsealOptions {
    fn default() -> Self {
        Self {
            game_filter: GameFilter::Disabled,
            tcp_ports: "1024-65535".into(),
            udp_ports: "1024-65535".into(),
            ip_set: IpSet::None,
            youtube_ws: YoutubeWs::Disorder,
            discord_fake: String::new(),
            game_fake: String::new(),
        }
    }
}

impl FlowsealOptions {
    pub(crate) fn validate_for_engine(&self, engine: ZapretEngine) -> Result<(), String> {
        self.validate(&resource_dir(engine))
    }

    fn validate(&self, root: &Path) -> Result<(), String> {
        if !valid_ports(&self.tcp_ports) {
            return Err("GameFilter TCP: invalid port list (1–65535)".into());
        }
        if !valid_ports(&self.udp_ports) {
            return Err("GameFilter UDP: invalid port list (1–65535)".into());
        }
        for name in [&self.discord_fake, &self.game_fake] {
            if !name.is_empty()
                && (!valid_fake_name(name) || !root.join("bin").join(name).is_file())
            {
                return Err(format!("Flowseal packet file not found: {name}"));
            }
        }
        Ok(())
    }

    fn game_ports(&self) -> (&str, &str) {
        let tcp = matches!(self.game_filter, GameFilter::Tcp | GameFilter::All);
        let udp = matches!(self.game_filter, GameFilter::Udp | GameFilter::All);
        (
            if tcp { &self.tcp_ports } else { "12" },
            if udp { &self.udp_ports } else { "12" },
        )
    }

    fn ipset_path(&self, root: &Path, runtime: &Path) -> Result<PathBuf, String> {
        match self.ip_set {
            IpSet::Loaded => Ok(root.join("lists/ipset-all.txt.backup")),
            IpSet::None => Ok(root.join("lists/ipset-all.txt")),
            IpSet::Any => {
                let path = runtime.join("flowseal-ipset-any.txt");
                if !path.is_file() {
                    json_storage::write_atomic(&path, b"")?;
                }
                Ok(path)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GameFilter {
    Disabled,
    Tcp,
    Udp,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IpSet {
    None,
    Loaded,
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum YoutubeWs {
    Disabled,
    Fake,
    Disorder,
    Disorder2,
}

impl YoutubeWs {
    fn key(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::Fake => "ws-fake",
            Self::Disorder => "ws-disorder",
            Self::Disorder2 => "ws-disorder2",
        }
    }
}

#[derive(Deserialize)]
struct WsArguments {
    options: Vec<String>,
    profile: Vec<String>,
}

fn resource_dir(engine: ZapretEngine) -> PathBuf {
    match engine {
        ZapretEngine::Classic => paths::resources_zapret_dir()
            .join("flowseal")
            .join(CLASSIC_VERSION),
        ZapretEngine::Zapret2 => paths::resources_zapret2_dir(),
    }
}

pub fn is_bundled_classic(path: &Path) -> bool {
    path.parent() == Some(resource_dir(ZapretEngine::Classic).as_path())
}

pub fn fake_files(engine: ZapretEngine) -> Result<Vec<String>, String> {
    let entries =
        std::fs::read_dir(resource_dir(engine).join("bin")).map_err(|error| error.to_string())?;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if valid_fake_name(&name) && entry.path().is_file() {
            names.push(name);
        }
    }
    names.sort_unstable();
    Ok(names)
}

fn valid_fake_name(name: &str) -> bool {
    name.strip_suffix(".bin").is_some()
        && !name.to_ascii_uppercase().starts_with("ACTIVE_")
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

fn valid_ports(value: &str) -> bool {
    fn port(value: &str) -> Option<u16> {
        if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        value.parse::<u16>().ok().filter(|port| *port > 0)
    }
    value.split(',').all(|entry| {
        if let Some((start, end)) = entry.split_once('-') {
            matches!((port(start), port(end)), (Some(start), Some(end)) if start <= end)
        } else {
            port(entry).is_some()
        }
    })
}

pub fn configure_classic(
    command: &mut Command,
    root: &Path,
    options: &FlowsealOptions,
) -> Result<(), String> {
    options.validate(root)?;
    let (tcp, udp) = options.game_ports();
    command
        .env("GameFilter", tcp)
        .env("GameFilterTCP", tcp)
        .env("GameFilterUDP", udp)
        .env(
            "ZUI_FLOWSEAL_IPSET",
            options.ipset_path(root, &paths::data_dir().join("runtime"))?,
        );
    Ok(())
}

pub fn classic_line(line: &str, options: &FlowsealOptions) -> String {
    let normalized = line.trim().to_ascii_lowercase();
    if matches!(
        normalized.as_str(),
        "call service.bat load_game_filter"
            | "call service.bat load_user_lists"
            | "call service.bat status_zapret"
    ) {
        return "rem ZUI manages bundled Flowseal options".into();
    }

    let mut line = line.replace("%LISTS%ipset-all.txt", "%ZUI_FLOWSEAL_IPSET%");
    if !options.discord_fake.is_empty() {
        line = line.replace("ACTIVE_DISCORD_UDP.bin", &options.discord_fake);
    }
    if !options.game_fake.is_empty() {
        line = line.replace("ACTIVE_GAME_UDP.bin", &options.game_fake);
    }
    line
}

pub fn zapret2_arguments(
    root: &Path,
    runtime: &Path,
    template: Vec<String>,
    options: &FlowsealOptions,
) -> Result<Vec<String>, String> {
    options.validate(root)?;
    let path = root.join("youtube-ws.json");
    let data =
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let modes: HashMap<String, WsArguments> =
        serde_json::from_str(&data).map_err(|error| format!("{}: {error}", path.display()))?;
    let ws = modes
        .get(options.youtube_ws.key())
        .ok_or("Missing Flowseal YouTube WS mode")?;
    let (tcp, udp) = options.game_ports();
    let ipset = options.ipset_path(root, runtime)?;
    let mut result = Vec::with_capacity(template.len() + ws.profile.len() + ws.options.len());
    for argument in template {
        match argument.as_str() {
            "{youtubeOptions}" => result.extend(ws.options.iter().cloned()),
            "{youtubeProfile}" => result.extend(ws.profile.iter().cloned()),
            "--ipset=lists/ipset-all.txt" => result.push(format!("--ipset={}", ipset.display())),
            _ => {
                let argument = argument.replace("{gameTcp}", tcp).replace("{gameUdp}", udp);
                let override_fakes = argument == "--lua-init=@lua/blobs.lua"
                    && (!options.discord_fake.is_empty() || !options.game_fake.is_empty());
                result.push(argument);
                if override_fakes {
                    result.push("--lua-init=@lua/zui-active-fakes.lua".into());
                }
            }
        }
    }
    Ok(result)
}

pub fn configure_zapret2(command: &mut Command, options: &FlowsealOptions) {
    command
        .env("ZUI_FLOWSEAL_DISCORD_FAKE", &options.discord_fake)
        .env("ZUI_FLOWSEAL_GAME_FAKE", &options.game_fake);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ranges_and_rejects_shell_metacharacters() {
        for value in ["53", "1024-1934,1936-65535"] {
            assert!(valid_ports(value), "{value}");
        }
        for value in ["", "0", "65536", "80-", "81-80", "80, 90", "80&whoami"] {
            assert!(!valid_ports(value), "{value}");
        }
        assert!(!valid_fake_name("../blob.bin"));
        assert!(!valid_fake_name("ACTIVE_GAME_UDP.bin"));
    }

    #[test]
    fn expands_every_flowseal_preset_with_each_youtube_mode() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/zapret2");
        let mut count = 0;
        for entry in std::fs::read_dir(root.join("presets")).unwrap() {
            let entry = entry.unwrap();
            let template: Vec<String> = std::fs::read_to_string(entry.path())
                .unwrap()
                .lines()
                .filter(|line| line.starts_with("--") || line.starts_with('{'))
                .map(str::to_owned)
                .collect();
            for mode in [
                YoutubeWs::Disabled,
                YoutubeWs::Fake,
                YoutubeWs::Disorder,
                YoutubeWs::Disorder2,
            ] {
                let options = FlowsealOptions {
                    game_filter: GameFilter::Tcp,
                    tcp_ports: "1936-65535".into(),
                    ip_set: IpSet::Loaded,
                    youtube_ws: mode,
                    discord_fake: "stun.bin".into(),
                    ..FlowsealOptions::default()
                };
                let args = zapret2_arguments(&root, &root, template.clone(), &options).unwrap();
                assert!(args
                    .iter()
                    .all(|arg| arg.starts_with("--") && !arg.contains('{')));
                assert!(args.iter().any(|arg| arg.contains("1936-65535")));
                assert!(args.iter().any(|arg| arg.ends_with("ipset-all.txt.backup")));
                assert!(args.iter().any(|arg| arg.ends_with("zui-active-fakes.lua")));
                assert_eq!(
                    args.iter().any(|arg| arg == "--name=GooglevideoWS"),
                    mode != YoutubeWs::Disabled
                );
            }
            count += 1;
        }
        assert_eq!(count, 24);
    }
    #[test]
    #[ignore = "runs the bundled Windows winws2 in --dry-run mode"]
    fn bundled_zapret2_binary_accepts_all_flowseal_presets() {
        let root = std::fs::canonicalize(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/zapret2"),
        )
        .unwrap();
        let root = PathBuf::from(root.to_string_lossy().trim_start_matches(r"\\?\"));
        let root = root.as_path();
        let mut checked = 0;
        for entry in std::fs::read_dir(root.join("presets")).unwrap() {
            let entry = entry.unwrap();
            let template: Vec<String> = std::fs::read_to_string(entry.path())
                .unwrap()
                .lines()
                .filter(|line| line.starts_with("--") || line.starts_with('{'))
                .map(str::to_owned)
                .collect();
            for youtube_ws in [
                YoutubeWs::Disabled,
                YoutubeWs::Fake,
                YoutubeWs::Disorder,
                YoutubeWs::Disorder2,
            ] {
                let options = FlowsealOptions {
                    youtube_ws,
                    ..FlowsealOptions::default()
                };
                let args = zapret2_arguments(root, root, template.clone(), &options).unwrap();
                let output = Command::new(root.join("exe/winws2.exe"))
                    .current_dir(root)
                    .arg("--dry-run")
                    .args(&args)
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{} {youtube_ws:?}: stdout={} stderr={}",
                    entry.path().display(),
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
                checked += 1;
            }
        }
        assert_eq!(checked, 96);
    }
}
