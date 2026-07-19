//! Enterprise commands for Gibraltar-Code v2

use anyhow::Result;
use clap::Subcommand;
use colored::*;

use crate::license::{LicenseManager, LicenseTier};

#[derive(Subcommand)]
pub enum EnterpriseCommands {
    /// Register for Enterprise trial (7 days)
    Register {
        /// GitHub username (optional, uses git config if not provided)
        #[arg(long)]
        user: Option<String>,
    },
    /// Show license status
    Status,
    /// Remove license and logout
    Logout,
}

pub fn handle_command(cmd: EnterpriseCommands, json: bool) -> Result<()> {
    match cmd {
        EnterpriseCommands::Register { user } => register(user, json),
        EnterpriseCommands::Status => status(json),
        EnterpriseCommands::Logout => logout(json),
    }
}

fn register(user: Option<String>, json: bool) -> Result<()> {
    let manager = LicenseManager::new()?;

    // Check if already registered
    if let Ok(existing) = manager.load_license() {
        if manager.is_valid(&existing) {
            if json {
                println!(r#"{{"error": "Already registered", "tier": "{:?}"}}"#, existing.tier);
            } else {
                println!("{} Already registered as {} ({})",
                    "!".yellow(),
                    existing.github_user.as_deref().unwrap_or("unknown"),
                    format!("{:?}", existing.tier).cyan()
                );
            }
            return Ok(());
        }
    }

    // Get GitHub user from git config if not provided
    let github_user = match user {
        Some(u) => Some(u),
        None => {
            // Try to get from git config
            if let Ok(sync) = crate::sync::GitSync::open() {
                sync.get_git_user().ok()
            } else {
                None
            }
        }
    };

    // Register for trial
    let license = manager.register_trial(github_user.clone())?;

    if json {
        println!("{}", serde_json::to_string_pretty(&license)?);
    } else {
        println!("{} Enterprise trial activated!", "✓".green().bold());
        println!("  User: {}", github_user.as_deref().unwrap_or("(not set)").cyan());
        println!("  Machine: {}", license.machine_name);
        println!("  Trial ends: {}", license.trial_end.unwrap().format("%Y-%m-%d"));
        println!();
        println!("  Enterprise features now available:");
        println!("    • {} - Git-based team sync", "gibraltar-code sync".cyan());
        println!("    • {} - Auto-sync daemon", "gibraltar-code sync --watch".cyan());
        println!("    • Desktop notifications for team updates");
    }

    Ok(())
}

fn status(json: bool) -> Result<()> {
    let manager = LicenseManager::new()?;

    match manager.load_license() {
        Ok(license) => {
            let valid = manager.is_valid(&license);
            let tier = if valid { license.tier } else { LicenseTier::Free };
            let days_remaining = manager.trial_days_remaining().unwrap_or(0);

            if json {
                println!(r#"{{
  "tier": "{:?}",
  "valid": {},
  "github_user": {},
  "machine": "{}",
  "hardware_id": "{}",
  "trial_days_remaining": {},
  "last_validated": "{}"
}}"#,
                    tier,
                    valid,
                    license.github_user.as_ref().map(|u| format!("\"{}\"", u)).unwrap_or("null".to_string()),
                    license.machine_name,
                    &license.hardware_id[..8],
                    days_remaining,
                    license.last_validated.to_rfc3339()
                );
            } else {
                let tier_str = match tier {
                    LicenseTier::Free => "FREE".yellow(),
                    LicenseTier::Trial => "TRIAL".cyan(),
                    LicenseTier::Enterprise => "ENTERPRISE".green(),
                };

                println!("{}", "Enterprise Status".cyan().bold());
                println!("  Tier: {}", tier_str);
                println!("  Valid: {}", if valid { "yes".green() } else { "no".red() });

                if let Some(user) = &license.github_user {
                    println!("  User: {}", user);
                }
                println!("  Machine: {}", license.machine_name);
                println!("  Hardware ID: {}...", &license.hardware_id[..8]);

                if tier == LicenseTier::Trial && days_remaining > 0 {
                    println!("  Trial: {} days remaining", days_remaining.to_string().yellow());
                } else if tier == LicenseTier::Trial && days_remaining == 0 {
                    println!("  Trial: {}", "expired".red());
                }

                if tier == LicenseTier::Free {
                    println!();
                    println!("  Run '{}' for 7-day trial", "gibraltar-code enterprise register".cyan());
                }
            }
        }
        Err(_) => {
            if json {
                println!(r#"{{"tier": "free", "valid": true, "registered": false}}"#);
            } else {
                println!("{}", "Enterprise Status".cyan().bold());
                println!("  Tier: {}", "FREE".yellow());
                println!("  Not registered for Enterprise features");
                println!();
                println!("  Run '{}' for 7-day trial", "gibraltar-code enterprise register".cyan());
            }
        }
    }

    Ok(())
}

fn logout(json: bool) -> Result<()> {
    let manager = LicenseManager::new()?;
    manager.remove_license()?;

    if json {
        println!(r#"{{"logged_out": true}}"#);
    } else {
        println!("{} Logged out from Enterprise", "✓".green());
        println!("  You can still use FREE features (local-only)");
    }

    Ok(())
}
