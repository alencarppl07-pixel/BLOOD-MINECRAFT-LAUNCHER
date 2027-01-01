//! Probe two Launch API replies offline. No account, assets or game execution.
//! Contract: https://github.com/horizon-rust/horizon/blob/66610a21ef0f07dd79a9c333f58d96a10c3b4186/docs/api/launch.md
use serde_json::{Value, json};
use std::{env, fs, path::Path};

fn check(api: &Value, required: &[&str]) -> Result<(), String> {
    let version = api["launch_api"].as_str().unwrap_or_default();
    let patch = version
        .strip_prefix("0.1.")
        .and_then(|n| n.parse::<u16>().ok());
    if !matches!(patch, Some(3..)) {
        return Err(format!("unsupported Launch API: {version:?}"));
    }
    if api["minecraft"] != "26.4.1" {
        return Err(format!("unexpected game version: {}", api["minecraft"]));
    }
    let options = api["options"].as_array().ok_or("no option list")?;
    for &name in required {
        if !options.iter().any(|entry| entry["name"] == name) {
            return Err(format!("missing option: {name}"));
        }
    }
    Ok(())
}

fn inspect(client: &Value, prepare: &Value) -> Result<Value, String> {
    check(
        client,
        &["--resources", "--game-dir", "--home", "--session-stdin"],
    )?;
    check(
        prepare,
        &["--output", "--complete", "--check", "--progress"],
    )?;
    if prepare["java_major"] != 25 {
        return Err(format!(
            "unexpected Java version: {}",
            prepare["java_major"]
        ));
    }
    Ok(json!({
        "minecraft": client["minecraft"],
        "client_api": client["launch_api"],
        "prepare_api": prepare["launch_api"],
        "java_major": prepare["java_major"],
        "check": "launch-api-only",
        "game_started": false
    }))
}

fn read(path: &Path) -> Result<Value, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

fn main() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [client, prepare] = &args[..] else {
        return Err("usage: blood-compat client.json prepare.json".into());
    };
    println!(
        "{}",
        inspect(&read(client.as_ref())?, &read(prepare.as_ref())?)?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pair() -> (Value, Value) {
        let client = json!({"launch_api":"0.1.3","minecraft":"26.4.1","options":[
            {"name":"--game-dir"},{"name":"--home"},{"name":"--resources"},{"name":"--session-stdin"}]});
        let prepare = json!({"launch_api":"0.1.3","minecraft":"26.4.1","java_major":25,"options":[
            {"name":"--output"},{"name":"--check"},{"name":"--complete"},{"name":"--progress"}]});
        (client, prepare)
    }
    #[test]
    fn checks_capabilities_without_approving_gameplay() {
        let (c, p) = pair();
        assert_eq!(inspect(&c, &p).unwrap()["game_started"], false);
    }
    #[test]
    fn rejects_mixed_clients_and_preparers() {
        let (c, mut p) = pair();
        p["minecraft"] = json!("26.3");
        assert!(inspect(&c, &p).is_err());
    }
    #[test]
    fn requires_a_private_session_channel() {
        let (mut c, p) = pair();
        c["options"][3]["name"] = json!("--session-file");
        assert!(inspect(&c, &p).unwrap_err().contains("--session-stdin"));
    }
    #[test]
    fn rejects_unreviewed_api_lines() {
        let (mut c, p) = pair();
        c["launch_api"] = json!("0.2.0");
        assert!(inspect(&c, &p).is_err());
    }
}
