//! Git-based sync for Gibraltar-Code v2
//! Reference: Gibraltar-Task's git.rs implementation

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use colored::*;
use git2::{Repository, StatusOptions, FetchOptions, RemoteCallbacks, Cred};
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::storage::get_gibraltar_code_dir;

/// Safety limits (from Gibraltar-Task patterns)
const MAX_DIFF_FILES: usize = 100;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncStatus {
    pub last_sync: DateTime<Utc>,
    pub pending_incoming: usize,
    pub pending_outgoing: usize,
    pub has_conflicts: bool,
}

#[derive(Debug, Clone)]
pub struct ChangedFile {
    pub path: String,
    pub change_type: ChangeType,
}

#[derive(Debug, Clone)]
pub enum ChangeType {
    Added,
    Modified,
    Deleted,
}

#[derive(Debug, Clone)]
pub enum ConflictResolution {
    KeepLocal,
    AcceptRemote,
    Interactive,
    NoConflict,
}

pub struct GitSync {
    repo: Repository,
}

impl GitSync {
    /// Open repository from current directory
    pub fn open() -> Result<Self> {
        let repo = Repository::open_from_env()
            .context("Not a git repository. Run 'git init' first.")?;
        Ok(Self { repo })
    }

    /// Get the current git user name
    pub fn get_git_user(&self) -> Result<String> {
        let config = self.repo.config()?;
        config.get_string("user.name")
            .or_else(|_| config.get_string("user.email"))
            .or_else(|_| -> std::result::Result<String, git2::Error> {
                Ok(whoami::username())
            })
            .context("Could not determine git user")
    }

    /// Fetch from remote
    pub fn fetch_remote(&self, remote_name: &str) -> Result<()> {
        let mut remote = self.repo.find_remote(remote_name)
            .context(format!("Remote '{}' not found", remote_name))?;

        let mut callbacks = RemoteCallbacks::new();

        // SSH key authentication from agent
        callbacks.credentials(|_url, username_from_url, _allowed_types| {
            Cred::ssh_key_from_agent(username_from_url.unwrap_or("git"))
        });

        let mut opts = FetchOptions::new();
        opts.remote_callbacks(callbacks);

        remote.fetch(&["refs/heads/*:refs/remotes/origin/*"], Some(&mut opts), None)
            .context("Failed to fetch from remote")?;

        Ok(())
    }

    /// Check for local changes in .gibraltar-code/
    pub fn get_local_changes(&self) -> Result<Vec<ChangedFile>> {
        let mut opts = StatusOptions::new();
        opts.include_untracked(true);
        opts.recurse_untracked_dirs(true);

        let statuses = self.repo.statuses(Some(&mut opts))?;
        let mut changes = Vec::new();

        for entry in statuses.iter() {
            if let Some(path) = entry.path() {
                if path.starts_with(".gibraltar-code/") {
                    let change_type = if entry.status().is_index_new() || entry.status().is_wt_new() {
                        ChangeType::Added
                    } else if entry.status().is_index_deleted() || entry.status().is_wt_deleted() {
                        ChangeType::Deleted
                    } else {
                        ChangeType::Modified
                    };

                    changes.push(ChangedFile {
                        path: path.to_string(),
                        change_type,
                    });

                    if changes.len() >= MAX_DIFF_FILES {
                        break;
                    }
                }
            }
        }

        Ok(changes)
    }

    /// Stage .gibraltar-code/ changes
    pub fn stage_gibraltar_code_changes(&self) -> Result<()> {
        let mut index = self.repo.index()?;

        // Add all .gibraltar-code/ files
        index.add_all([".gibraltar-code/*"].iter(), git2::IndexAddOption::DEFAULT, None)?;
        index.write()?;

        Ok(())
    }

    /// Commit staged changes
    pub fn commit(&self, message: &str) -> Result<git2::Oid> {
        let mut index = self.repo.index()?;
        let tree_id = index.write_tree()?;
        let tree = self.repo.find_tree(tree_id)?;

        let head = self.repo.head()?;
        let parent = head.peel_to_commit()?;

        let sig = self.repo.signature()?;

        let commit_id = self.repo.commit(
            Some("HEAD"),
            &sig,
            &sig,
            message,
            &tree,
            &[&parent],
        )?;

        Ok(commit_id)
    }

    /// Push to remote
    pub fn push_remote(&self, remote_name: &str, branch: &str) -> Result<()> {
        let mut remote = self.repo.find_remote(remote_name)?;

        let mut callbacks = RemoteCallbacks::new();
        callbacks.credentials(|_url, username_from_url, _allowed_types| {
            Cred::ssh_key_from_agent(username_from_url.unwrap_or("git"))
        });

        let mut push_opts = git2::PushOptions::new();
        push_opts.remote_callbacks(callbacks);

        let refspec = format!("refs/heads/{}:refs/heads/{}", branch, branch);
        remote.push(&[&refspec], Some(&mut push_opts))?;

        Ok(())
    }

    /// Get current branch name
    pub fn current_branch(&self) -> Result<String> {
        let head = self.repo.head()?;
        let branch = head.shorthand().unwrap_or("main");
        Ok(branch.to_string())
    }

    /// Check if there are remote changes
    pub fn has_remote_changes(&self, remote_name: &str) -> Result<bool> {
        let branch = self.current_branch()?;
        let local_ref = format!("refs/heads/{}", branch);
        let remote_ref = format!("refs/remotes/{}/{}", remote_name, branch);

        let local = self.repo.find_reference(&local_ref)
            .and_then(|r| r.peel_to_commit())
            .ok();
        let remote = self.repo.find_reference(&remote_ref)
            .and_then(|r| r.peel_to_commit())
            .ok();

        match (local, remote) {
            (Some(l), Some(r)) => Ok(l.id() != r.id()),
            _ => Ok(false),
        }
    }

    /// Pull (fetch + merge)
    pub fn pull(&self, remote_name: &str) -> Result<()> {
        self.fetch_remote(remote_name)?;

        let branch = self.current_branch()?;
        let remote_ref = format!("refs/remotes/{}/{}", remote_name, branch);

        // Get the remote branch
        let fetch_head = self.repo.find_reference(&remote_ref)?;
        let fetch_commit = fetch_head.peel_to_commit()?;

        // Merge
        let annotated_commit = self.repo.find_annotated_commit(fetch_commit.id())?;
        let (merge_analysis, _) = self.repo.merge_analysis(&[&annotated_commit])?;

        if merge_analysis.is_up_to_date() {
            return Ok(());
        }

        if merge_analysis.is_fast_forward() {
            // Fast-forward merge
            let refname = format!("refs/heads/{}", branch);
            let mut reference = self.repo.find_reference(&refname)?;
            reference.set_target(fetch_commit.id(), "Fast-forward")?;
            self.repo.set_head(&refname)?;
            self.repo.checkout_head(Some(git2::build::CheckoutBuilder::default().force()))?;
        }

        Ok(())
    }
}

/// Sync command implementation
pub fn sync_command(check_only: bool, json: bool) -> Result<()> {
    let git = GitSync::open()?;
    let gibraltar_code_dir = get_gibraltar_code_dir()?;

    if !gibraltar_code_dir.exists() {
        anyhow::bail!("Gibraltar-Code not initialized. Run 'gibraltar-code init' first.");
    }

    // 1. Check for local changes
    let local_changes = git.get_local_changes()?;

    if check_only {
        // Just fetch and report
        if let Err(e) = git.fetch_remote("origin") {
            if !json {
                println!("{} Could not fetch remote: {}", "⚠".yellow(), e);
            }
        }

        let has_remote = git.has_remote_changes("origin").unwrap_or(false);

        if json {
            println!(r#"{{"local_changes": {}, "remote_changes": {}}}"#,
                local_changes.len(), has_remote);
        } else {
            println!("{}", "Sync Check".cyan().bold());
            println!("  Local changes: {}", local_changes.len());
            println!("  Remote changes: {}", if has_remote { "yes" } else { "no" });
        }

        return Ok(());
    }

    // 2. Pull remote changes first
    if !json {
        println!("{} Fetching remote changes...", "→".cyan());
    }

    if let Err(e) = git.pull("origin") {
        if !json {
            println!("{} Could not pull: {} (continuing with local)", "⚠".yellow(), e);
        }
    }

    // 3. Stage and commit local changes
    if !local_changes.is_empty() {
        if !json {
            println!("{} Staging {} local changes...", "→".cyan(), local_changes.len());
        }

        git.stage_gibraltar_code_changes()?;

        let user = git.get_git_user().unwrap_or_else(|_| "unknown".to_string());
        let message = format!("gibraltar-code: sync by {}", user);
        git.commit(&message)?;

        if !json {
            println!("{} Committed changes", "✓".green());
        }
    }

    // 4. Push to remote
    if !json {
        println!("{} Pushing to remote...", "→".cyan());
    }

    let branch = git.current_branch()?;
    if let Err(e) = git.push_remote("origin", &branch) {
        if !json {
            println!("{} Could not push: {}", "⚠".yellow(), e);
        }
    } else if !json {
        println!("{} Pushed to origin/{}", "✓".green(), branch);
    }

    // 5. Update sync timestamp
    update_last_sync()?;

    if json {
        println!(r#"{{"synced": true, "changes": {}}}"#, local_changes.len());
    } else {
        println!("{} Sync complete", "✓".green().bold());
    }

    Ok(())
}

fn update_last_sync() -> Result<()> {
    // Update session's last_sync timestamp
    if let Ok(session_name) = crate::storage::get_current_session() {
        let base = get_gibraltar_code_dir()?;
        let session_file = base.join("sessions").join(format!("{}.json", session_name));

        if session_file.exists() {
            let content = std::fs::read_to_string(&session_file)?;
            let mut session: serde_json::Value = serde_json::from_str(&content)?;
            session["last_sync"] = serde_json::json!(Utc::now().to_rfc3339());
            std::fs::write(&session_file, serde_json::to_string_pretty(&session)?)?;
        }
    }
    Ok(())
}

fn whoami_username() -> String {
    std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "unknown".to_string())
}

// Provide whoami module functionality
mod whoami {
    pub fn username() -> String {
        super::whoami_username()
    }
}
