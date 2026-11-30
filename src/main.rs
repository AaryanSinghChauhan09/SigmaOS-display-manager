use std::env; use std::fs; use std::path::PathBuf;
fn state_path() -> PathBuf { dirs::state_dir().map(|p| p.join("sigmaos/display.json")).unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/display.json"))) }
fn load() -> sigmaos_display_manager::DisplayConfig {
    let path = state_path();
    if path.exists() { sigmaos_display_manager::DisplayConfig::from_json(&fs::read_to_string(&path).unwrap_or_default()).unwrap_or_default() }
    else { sigmaos_display_manager::DisplayConfig::new() }
}
fn save(cfg: &sigmaos_display_manager::DisplayConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { eprintln!("usage: sigmaos-display-manager <command>\ncommands: add list set path"); return Ok(()); }
    match args[0].as_str() {
        "add" => {
            if args.len() < 4 { return Err("usage: sigmaos-display-manager add <id> <user> <type>".into()); }
            let mut cfg = load();
            cfg.add_session(sigmaos_display_manager::DisplaySession { id: args[1].clone(), user: args[2].clone(), session_type: args[3].clone() })?;
            save(&cfg)?;
            println!("session '{}' added", args[1]);
        }
        "list" => { for session in load().list_sessions() { println!("{}: {} ({})", session.id, session.user, session.session_type); } }
        "set" => {
            if args.len() != 2 { return Err("usage: sigmaos-display-manager set <type>".into()); }
            let mut cfg = load();
            cfg.default_session = args[1].clone();
            save(&cfg)?;
            println!("default display manager set to '{}'", args[1]);
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
