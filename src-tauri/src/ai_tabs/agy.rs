//! Google Antigravity CLI (`agy`) as an AI tool in Home's menu (#117, #347):
//! where it's installed, and how it starts already connected.
//!
//! Antigravity CLI loads workspace MCP servers from
//! `<workspace>/.agents/mcp_config.json` (and doesn't take an inline
//! `--mcp-config` flag). Because every AI tab starts in Submarine's own
//! `ai-workspace` directory (mod.rs, `workspace`), `launch` writes only the
//! `SERVER` entry into `ai-workspace/.agents/mcp_config.json`, keeping any
//! other servers there intact.
//!
//! No address or token is written to the file: `agy` starts each stdio MCP
//! process (`submarine --mcp`, helper.rs) with its own environment, where
//! Submarine put `SUBMARINE_AI_ADDR`, `SUBMARINE_AI_TOKEN`, and
//! `SUBMARINE_AI_PID` for that tab. `timeoutSeconds: -1` disables
//! Antigravity's default 3-minute per-tool-call timeout so an approval card or
//! password prompt in Submarine isn't cut short.
//!
//! Antigravity signs in via your OS keyring (cached Google login) or
//! `GEMINI_API_KEY` if configured, neither of which is taken out.

use super::tools::{self, Launch, SERVER};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// Where Antigravity CLI (`agy`) is installed, if it is.
/// Intentionally does not fall back to `/usr/bin/antigravity`, which is the
/// desktop Electron IDE rather than the standalone `agy` agent CLI.
pub(crate) fn find() -> Option<PathBuf> {
    let mut places: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
            places.push(local.join(r"agy\bin\agy.exe"));
            places.push(local.join(r"agy\bin\agy.cmd"));
        }
        if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
            places.push(appdata.join(r"npm\agy.cmd"));
        }
        tools::find_program(places, &["agy.exe", "agy.cmd"])
    }
    #[cfg(not(windows))]
    {
        if let Some(home) = tools::home() {
            places.push(home.join(".local/bin/agy"));
        }
        places.push(PathBuf::from("/opt/homebrew/bin/agy"));
        places.push(PathBuf::from("/usr/local/bin/agy"));
        tools::find_program(places, &["agy"])
    }
}

/// The `mcpServers` entry written into `ai-workspace/.agents/mcp_config.json`.
/// Contains only the helper path and args — never tokens or channel addresses.
pub(crate) fn mcp_entry(helper: &Path) -> Value {
    json!({
        "command": helper.to_string_lossy().into_owned(),
        "args": ["--mcp"],
        "timeoutSeconds": -1,
    })
}

/// Write or update only `mcpServers[SERVER]` inside `agents_dir/mcp_config.json`.
pub(crate) fn write_mcp_config(agents_dir: &Path, helper: &Path) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("Couldn't write Antigravity's MCP settings: {e}");
    ensure_private_dir(agents_dir).map_err(|e| format!("Couldn't write Antigravity's MCP settings: {e}"))?;
    let file = agents_dir.join("mcp_config.json");
    if let Ok(meta) = std::fs::symlink_metadata(&file) {
        if meta.file_type().is_symlink() || !meta.is_file() {
            return Err("Antigravity's mcp_config.json isn't a plain file.".into());
        }
    }
    let mut root = match std::fs::read(&file) {
        Ok(bytes) if bytes.iter().all(u8::is_ascii_whitespace) => Map::new(),
        Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
            Ok(Value::Object(obj)) => obj,
            Ok(_) => return Err("Antigravity's mcp_config.json isn't a JSON object.".into()),
            Err(e) => return Err(format!("Couldn't read Antigravity's mcp_config.json: {e}")),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Map::new(),
        Err(e) => return Err(fail(e)),
    };
    let servers = match root.entry("mcpServers").or_insert_with(|| Value::Object(Map::new())) {
        Value::Object(obj) => obj,
        _ => return Err("Antigravity's mcp_config.json `mcpServers` isn't a JSON object.".into()),
    };
    servers.insert(SERVER.to_string(), mcp_entry(helper));
    let mut body = serde_json::to_vec_pretty(&Value::Object(root)).map_err(|e| e.to_string())?;
    body.push(b'\n');
    std::fs::write(&file, body).map_err(fail)
}

fn ensure_private_dir(dir: &Path) -> Result<(), String> {
    if let Ok(meta) = std::fs::symlink_metadata(dir) {
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Err(format!("{} isn't a plain folder.", dir.display()));
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
        match std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.to_string()),
        }
        let m = std::fs::symlink_metadata(dir).map_err(|e| e.to_string())?;
        // SAFETY: geteuid always succeeds on Unix.
        if !m.is_dir() || m.file_type().is_symlink() || m.uid() != unsafe { libc::geteuid() } {
            return Err(format!("{} isn't a folder of yours.", dir.display()));
        }
        if m.mode() & 0o777 != 0o700 {
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())
    }
}

/// Antigravity CLI at `agy`, connected to Submarine's MCP server at `helper`.
pub(crate) fn launch(agy: &Path, helper: &Path, data_dir: Option<&Path>) -> Result<Launch, String> {
    let dir = data_dir
        .ok_or("Couldn't find Submarine's data folder.")?
        .join("ai-workspace")
        .join(".agents");
    write_mcp_config(&dir, helper)?;
    let env = tools::path_with(agy);
    let env_remove = super::CREDENTIAL_ENV.to_vec();
    #[cfg(windows)]
    if tools::is_cmd(agy) {
        let (program, args) = tools::through_cmd(agy, Vec::new(), "Antigravity")?;
        return Ok(Launch { program, args, env, env_remove });
    }
    Ok(Launch { program: agy.to_path_buf(), args: Vec::new(), env, env_remove })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("submarine-agy-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn mcp_entry_names_helper_and_no_secret() {
        let e = mcp_entry(Path::new("/Applications/Submarine.app/Contents/MacOS/submarine"));
        assert_eq!(e["command"], "/Applications/Submarine.app/Contents/MacOS/submarine");
        assert_eq!(e["args"], json!(["--mcp"]));
        assert_eq!(e["timeoutSeconds"], -1);
        assert!(e.get("env").is_none());
        let text = e.to_string();
        assert!(!text.contains("SUBMARINE_AI_TOKEN"));
        assert!(!text.contains("SUBMARINE_AI_ADDR"));
    }

    #[test]
    fn write_mcp_config_preserves_other_servers_and_updates_bridge() {
        let root = temp_dir("merge");
        let agents = root.join(".agents");
        std::fs::create_dir_all(&agents).unwrap();
        let cfg = agents.join("mcp_config.json");
        std::fs::write(
            &cfg,
            r#"{"mcpServers":{"other":{"command":"echo"},"submarine-ssh-bridge":{"command":"/old"}},"extra":true}"#,
        )
        .unwrap();

        write_mcp_config(&agents, Path::new("/usr/bin/submarine")).unwrap();
        let parsed: Value = serde_json::from_slice(&std::fs::read(&cfg).unwrap()).unwrap();
        assert_eq!(parsed["extra"], true);
        assert_eq!(parsed["mcpServers"]["other"]["command"], "echo");
        assert_eq!(parsed["mcpServers"][SERVER]["command"], "/usr/bin/submarine");
        assert_eq!(parsed["mcpServers"][SERVER]["args"], json!(["--mcp"]));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn write_mcp_config_refuses_corrupt_json() {
        let root = temp_dir("corrupt");
        let agents = root.join(".agents");
        std::fs::create_dir_all(&agents).unwrap();
        std::fs::write(agents.join("mcp_config.json"), b"{not-json").unwrap();
        assert!(write_mcp_config(&agents, Path::new("/usr/bin/submarine")).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn write_mcp_config_refuses_symlink() {
        let root = temp_dir("symlink");
        let agents = root.join(".agents");
        std::fs::create_dir_all(&agents).unwrap();
        let victim = root.join("victim");
        std::fs::write(&victim, b"untouched").unwrap();
        std::os::unix::fs::symlink(&victim, agents.join("mcp_config.json")).unwrap();
        assert!(write_mcp_config(&agents, Path::new("/usr/bin/submarine")).is_err());
        assert_eq!(std::fs::read(&victim).unwrap(), b"untouched");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn launch_writes_config_and_strips_cloud_credentials() {
        let data = temp_dir("launch");
        std::fs::create_dir_all(data.join("ai-workspace")).unwrap();
        let l = launch(Path::new("/home/me/.local/bin/agy"), Path::new("/usr/bin/submarine"), Some(&data)).unwrap();
        assert_eq!(l.env_remove, super::super::CREDENTIAL_ENV);
        assert!(l.env.iter().any(|(k, v)| k == "PATH" && v.starts_with("/home/me/.local/bin")));
        let cfg = data.join("ai-workspace/.agents/mcp_config.json");
        let parsed: Value = serde_json::from_slice(&std::fs::read(cfg).unwrap()).unwrap();
        assert_eq!(parsed["mcpServers"][SERVER]["command"], "/usr/bin/submarine");
        #[cfg(not(windows))]
        {
            assert_eq!(l.program, PathBuf::from("/home/me/.local/bin/agy"));
            assert!(l.args.is_empty());
        }
        let _ = std::fs::remove_dir_all(&data);
    }

    #[cfg(windows)]
    #[test]
    fn a_cmd_wrapper_runs_through_cmd_exe() {
        let data = temp_dir("cmd");
        std::fs::create_dir_all(data.join("ai-workspace")).unwrap();
        let l = launch(Path::new(r"C:\Users\Paul M\AppData\Roaming\npm\agy.cmd"), Path::new(r"C:\s\submarine.exe"), Some(&data)).unwrap();
        assert!(l.program.ends_with("cmd.exe"));
        assert_eq!(l.args, vec!["/d", "/c", "call", r"C:\Users\Paul M\AppData\Roaming\npm\agy.cmd"]);
        let _ = std::fs::remove_dir_all(&data);
    }
}
