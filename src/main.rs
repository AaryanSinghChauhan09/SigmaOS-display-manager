//! SigmaOS display manager CLI application.

#![forbid(unsafe_code)]

use sigmaos_display_manager::{DisplayManager, DisplaySession, SessionType};
use std::path::PathBuf;
use std::process;
use tracing_subscriber::EnvFilter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing with SIGMAOS_LOG environment variable
    let log_level = std::env::var("SIGMAOS_LOG").unwrap_or_else(|_| "info".to_string());
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(&log_level)),
        )
        .init();

    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  add <user> <type> <command> - Add display session");
        eprintln!("  remove <id> - Remove session");
        eprintln!("  list - List all sessions");
        eprintln!("  list-active - List active sessions");
        eprintln!("  start <id> - Start session");
        eprintln!("  stop <id> - Stop session");
        eprintln!("  set-default <type> - Set default session type");
        eprintln!("  set-autologin <user> - Set autologin user");
        eprintln!("  clear-autologin - Clear autologin user");
        eprintln!("  configure-greeter <theme> <background> - Configure greeter");
        process::exit(1);
    }

    let config_path = dirs::state_dir()
        .map(|p| p.join("sigmaos/display.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/display.json"));

    let mut manager = match DisplayManager::new(config_path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to initialize display manager: {}", e);
            process::exit(1);
        }
    };

    let result = match args[1].as_str() {
        "add" => {
            if args.len() < 5 {
                eprintln!("Usage: {} add <user> <type> <command>", args[0]);
                process::exit(1);
            }
            let user = &args[2];
            let session_type = match args[3].as_str() {
                "wayland" => SessionType::Wayland,
                "x11" => SessionType::X11,
                "console" => SessionType::Console,
                _ => {
                    eprintln!("Invalid session type. Use: wayland, x11, console");
                    process::exit(1);
                }
            };
            let command = &args[4];
            let session = DisplaySession::new(user.clone(), session_type, command.clone());
            manager.add_session(session)?;
            manager.save()?;
            println!("Session added successfully");
            Ok(())
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <id>", args[0]);
                process::exit(1);
            }
            let removed = manager.remove_session(&args[2])?;
            if removed {
                manager.save()?;
                println!("Session removed successfully");
            } else {
                eprintln!("Session not found");
                process::exit(1);
            }
            Ok(())
        }
        "list" => {
            let sessions = manager.list_sessions();
            println!("Display Sessions:");
            for session in sessions {
                println!(
                    "  {}: {} ({:?}) - {:?}",
                    session.id, session.user, session.session_type, session.status
                );
            }
            Ok(())
        }
        "list-active" => {
            let sessions = manager.list_active_sessions();
            println!("Active Sessions:");
            for session in sessions {
                println!(
                    "  {}: {} ({:?})",
                    session.id, session.user, session.session_type
                );
            }
            Ok(())
        }
        "start" => {
            if args.len() < 3 {
                eprintln!("Usage: {} start <id>", args[0]);
                process::exit(1);
            }
            manager.start_session(&args[2])?;
            manager.save()?;
            println!("Session started successfully");
            Ok(())
        }
        "stop" => {
            if args.len() < 3 {
                eprintln!("Usage: {} stop <id>", args[0]);
                process::exit(1);
            }
            manager.stop_session(&args[2])?;
            manager.save()?;
            println!("Session stopped successfully");
            Ok(())
        }
        "set-default" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-default <type>", args[0]);
                process::exit(1);
            }
            manager.set_default_session(args[2].clone());
            manager.save()?;
            println!("Default session set successfully");
            Ok(())
        }
        "set-autologin" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-autologin <user>", args[0]);
                process::exit(1);
            }
            manager.set_autologin_user(args[2].clone());
            manager.save()?;
            println!("Autologin user set successfully");
            Ok(())
        }
        "clear-autologin" => {
            manager.clear_autologin_user();
            manager.save()?;
            println!("Autologin user cleared successfully");
            Ok(())
        }
        "configure-greeter" => {
            if args.len() < 4 {
                eprintln!("Usage: {} configure-greeter <theme> <background>", args[0]);
                process::exit(1);
            }
            manager.configure_greeter(args[2].clone(), args[3].clone());
            manager.save()?;
            println!("Greeter configured successfully");
            Ok(())
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    };

    result
}
