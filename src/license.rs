//! Enterprise licensing for Gibraltar-Code v2
//! Reference: SaaSClient-SideLicensingSystem patterns

use anyhow::{Context, Result};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use std::fs;
use std::path::PathBuf;

const GUARD8_API_URL: &str = "https://api.gibraltar.io";
const TRIAL_DAYS: i64 = 7;
const OFFLINE_GRACE_DAYS: i64 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LicenseTier {
    Free,
    Trial,
    Enterprise,
}

impl Default for LicenseTier {
    fn default() -> Self {
        LicenseTier::Free
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseInfo {
    pub api_key: String,
    pub hardware_id: String,
    pub github_user: Option<String>,
    pub tier: LicenseTier,
    pub trial_start: Option<DateTime<Utc>>,
    pub trial_end: Option<DateTime<Utc>>,
    pub subscription_end: Option<DateTime<Utc>>,
    pub last_validated: DateTime<Utc>,
    pub machine_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RegistrationRequest {
    pub hardware_id: String,
    pub github_user: Option<String>,
    pub app_version: String,
    pub machine_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RegistrationResponse {
    pub api_key: String,
    pub trial_end: DateTime<Utc>,
    pub success: bool,
    pub message: String,
}

pub struct LicenseManager {
    license_path: PathBuf,
    api_url: String,
}

impl LicenseManager {
    pub fn new() -> Result<Self> {
        let gibraltar_code_dir = crate::storage::get_gibraltar_code_dir()?;
        let license_path = gibraltar_code_dir.join(".license");

        Ok(Self {
            license_path,
            api_url: std::env::var("GUARD8_API_URL")
                .unwrap_or_else(|_| GUARD8_API_URL.to_string()),
        })
    }

    /// Get hardware ID for this machine
    pub fn get_hardware_id() -> Result<String> {
        let mut components = Vec::new();

        // Try machine-id on Linux
        if let Ok(content) = fs::read_to_string("/etc/machine-id") {
            components.push(content.trim().to_string());
        }

        // Try DMI board serial
        if let Ok(content) = fs::read_to_string("/sys/class/dmi/id/board_serial") {
            let serial = content.trim();
            if !serial.is_empty() && serial != "To be filled by O.E.M." {
                components.push(serial.to_string());
            }
        }

        // Fallback to hostname
        if components.is_empty() {
            if let Ok(hostname) = hostname::get() {
                components.push(hostname.to_string_lossy().to_string());
            }
        }

        if components.is_empty() {
            anyhow::bail!("Unable to generate hardware ID");
        }

        // Create SHA256 hash
        let combined = components.join("-");
        let mut hasher = Sha256::new();
        hasher.update(combined.as_bytes());
        let result = hasher.finalize();
        Ok(format!("{:x}", result)[..32].to_string())
    }

    /// Get current license tier
    pub fn get_tier(&self) -> LicenseTier {
        match self.load_license() {
            Ok(license) => {
                if self.is_valid(&license) {
                    license.tier
                } else {
                    LicenseTier::Free
                }
            }
            Err(_) => LicenseTier::Free,
        }
    }

    /// Check if a license is currently valid
    pub fn is_valid(&self, license: &LicenseInfo) -> bool {
        let now = Utc::now();

        match license.tier {
            LicenseTier::Free => true,
            LicenseTier::Trial => {
                if let Some(trial_end) = license.trial_end {
                    now < trial_end
                } else {
                    false
                }
            }
            LicenseTier::Enterprise => {
                // Check subscription end
                if let Some(sub_end) = license.subscription_end {
                    if now > sub_end {
                        return false;
                    }
                }
                // Allow offline grace period
                let grace_end = license.last_validated + Duration::days(OFFLINE_GRACE_DAYS);
                now < grace_end
            }
        }
    }

    /// Load license from file
    pub fn load_license(&self) -> Result<LicenseInfo> {
        if !self.license_path.exists() {
            anyhow::bail!("No license found. Run 'gibraltar-code enterprise register' first.");
        }

        let content = fs::read_to_string(&self.license_path)
            .context("Failed to read license file")?;

        // In production, this would be encrypted with AES-GCM
        // For now, we use plain JSON
        let license: LicenseInfo = serde_json::from_str(&content)
            .context("Invalid license file format")?;

        Ok(license)
    }

    /// Save license to file
    pub fn save_license(&self, license: &LicenseInfo) -> Result<()> {
        let content = serde_json::to_string_pretty(license)?;
        fs::write(&self.license_path, content)?;
        Ok(())
    }

    /// Register for trial
    pub fn register_trial(&self, github_user: Option<String>) -> Result<LicenseInfo> {
        let hardware_id = Self::get_hardware_id()?;
        let machine_name = hostname::get()
            .map(|h| h.to_string_lossy().to_string())
            .unwrap_or_else(|_| "unknown".to_string());

        let now = Utc::now();
        let trial_end = now + Duration::days(TRIAL_DAYS);

        // Generate API key with fingerprint components:
        // Format: cg-{tier}-{hw_fingerprint}-{user_hash}-{timestamp_hash}
        let user_component = github_user.as_deref().unwrap_or("anon");
        let mut key_hasher = Sha256::new();
        key_hasher.update(format!("{}:{}:{}:{}",
            hardware_id,
            user_component,
            machine_name,
            now.timestamp()
        ).as_bytes());
        let key_hash = format!("{:x}", key_hasher.finalize());

        let api_key = format!("cg-trial-{}-{}-{}",
            &hardware_id[..8],           // Hardware fingerprint (8 chars)
            &Self::hash_string(user_component)[..6],  // User hash (6 chars)
            &key_hash[..12]              // Unique key component (12 chars)
        );

        let license = LicenseInfo {
            api_key,
            hardware_id,
            github_user,
            tier: LicenseTier::Trial,
            trial_start: Some(now),
            trial_end: Some(trial_end),
            subscription_end: None,
            last_validated: now,
            machine_name,
        };

        self.save_license(&license)?;
        Ok(license)
    }

    /// Hash a string to a short hex digest
    fn hash_string(s: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(s.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// Get trial days remaining
    pub fn trial_days_remaining(&self) -> Result<i64> {
        let license = self.load_license()?;
        if let Some(trial_end) = license.trial_end {
            let remaining = trial_end - Utc::now();
            Ok(remaining.num_days().max(0))
        } else {
            Ok(0)
        }
    }

    /// Validate license with server (async version for background use)
    pub async fn validate_async(&self) -> Result<bool> {
        let mut license = self.load_license()?;

        // Try to validate with server
        let client = reqwest::Client::new();
        let response = client
            .get(&format!("{}/api/license/validate", self.api_url))
            .header("Authorization", format!("Bearer {}", license.api_key))
            .header("X-Hardware-ID", &license.hardware_id)
            .send()
            .await;

        match response {
            Ok(resp) if resp.status().is_success() => {
                license.last_validated = Utc::now();
                self.save_license(&license)?;
                Ok(true)
            }
            Ok(_) => Ok(false),
            Err(_) => {
                // Offline - check grace period
                Ok(self.is_valid(&license))
            }
        }
    }

    /// Require enterprise tier (gate feature)
    pub fn require_enterprise(&self, feature: &str) -> Result<()> {
        match self.get_tier() {
            LicenseTier::Enterprise | LicenseTier::Trial => Ok(()),
            LicenseTier::Free => {
                anyhow::bail!(
                    "Feature '{}' requires Enterprise license.\n\
                     Run 'gibraltar-code enterprise register' for a 7-day trial.",
                    feature
                );
            }
        }
    }

    /// Remove license (logout)
    pub fn remove_license(&self) -> Result<()> {
        if self.license_path.exists() {
            fs::remove_file(&self.license_path)?;
        }
        Ok(())
    }
}

impl Default for LicenseManager {
    fn default() -> Self {
        Self::new().expect("Failed to create LicenseManager")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hardware_id_generation() {
        let hw_id = LicenseManager::get_hardware_id();
        // Should either succeed or fail gracefully
        if let Ok(id) = hw_id {
            assert_eq!(id.len(), 32); // 32 hex chars
        }
    }

    #[test]
    fn test_license_tier_default() {
        assert_eq!(LicenseTier::default(), LicenseTier::Free);
    }
}
