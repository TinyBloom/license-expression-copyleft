use std::collections::HashMap;
use crate::models::{NewCopyleftStrength, NewLicense, LicenseDatabaseProvider};
use crate::license::License;
use crate::database_providers::{DatabaseError, JsonFileProvider};
use serde_json;
use std::fmt;

/// Legacy error type for backward compatibility
#[derive(Debug)]
pub enum LicenseDatabaseError {
    FileReadError(String),
    JsonParseError(String),
}

impl fmt::Display for LicenseDatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LicenseDatabaseError::FileReadError(msg) => write!(f, "Failed to read license file: {}", msg),
            LicenseDatabaseError::JsonParseError(msg) => write!(f, "Failed to parse JSON: {}", msg),
        }
    }
}

impl std::error::Error for LicenseDatabaseError {}

impl From<DatabaseError> for LicenseDatabaseError {
    fn from(err: DatabaseError) -> Self {
        match err {
            DatabaseError::FileReadError(msg) => LicenseDatabaseError::FileReadError(msg),
            DatabaseError::JsonParseError(msg) => LicenseDatabaseError::JsonParseError(msg),
            _ => LicenseDatabaseError::FileReadError(err.to_string()),
        }
    }
}

/// Loads all licenses from index.json file and returns them as a HashMap
/// This function reads the JSON file and maps the data to NewLicense format using NewCopyleftStrength
/// 
/// This is a legacy function for backward compatibility. 
/// For new code, use the generic database providers instead.
pub fn load_licenses_from_json() -> Result<HashMap<String, NewLicense>, LicenseDatabaseError> {
    let provider = JsonFileProvider::<NewCopyleftStrength>::new("index.json".to_string());
    provider.load_licenses().map_err(|e| e.into())
}

/// Legacy function that uses the old mapping logic for backward compatibility
pub fn load_licenses_from_json_legacy() -> Result<HashMap<String, NewLicense>, LicenseDatabaseError> {
    use std::fs;
    
    // Read the JSON file from project root directory
    let json_content = fs::read_to_string("index.json")
        .map_err(|e| LicenseDatabaseError::FileReadError(e.to_string()))?;
    
    // Parse the JSON into a vector of License objects
    let licenses: Vec<License> = serde_json::from_str(&json_content)
        .map_err(|e| LicenseDatabaseError::JsonParseError(e.to_string()))?;
    let mut license_db = HashMap::new();
    
    for license in licenses {
        // Map category to NewCopyleftStrength using exact category mapping
        let copyleft_strength: NewCopyleftStrength = match license.category.as_str() {
            "Copyleft" => NewCopyleftStrength::Copyleft,
            "Copyleft Limited" => NewCopyleftStrength::CopyleftLimited,
            "Permissive" => NewCopyleftStrength::Permissive,
            "Commercial" => NewCopyleftStrength::Commercial,
            "Proprietary Free" => NewCopyleftStrength::ProprietaryFree,
            "Public Domain" => NewCopyleftStrength::PublicDomain,
            "Free Restricted" => NewCopyleftStrength::FreeRestricted,
            "Source-available" => NewCopyleftStrength::SourceAvailable,
            "Unstated License" => NewCopyleftStrength::UnstatedLicense,
            "Patent License" => NewCopyleftStrength::PatentLicense,
            "CLA" => NewCopyleftStrength::CLA,
            _ => NewCopyleftStrength::UnstatedLicense,
        };
        
        // Also include other SPDX license keys for better matching
        let keys_to_insert = vec![
            license.license_key.to_lowercase(),
            license.spdx_license_key.as_ref().unwrap_or(&license.license_key).to_lowercase(),
        ];
        
        // Add any additional keys from other_spdx_license_keys
        for key in keys_to_insert {
            let new_license = NewLicense {
                id: key.clone(),
                name: license.spdx_license_key
                    .as_ref()
                    .unwrap_or(&license.license_key)
                    .to_string(),
                copyleft_strength: copyleft_strength.clone(),
            };
            license_db.insert(key, new_license);
        }
        
        // Also add keys from other_spdx_license_keys if available
        for other_key in &license.other_spdx_license_keys {
            let new_license = NewLicense {
                id: other_key.to_lowercase(),
                name: other_key.to_string(),
                copyleft_strength: copyleft_strength.clone(),
            };
            license_db.insert(other_key.to_lowercase(), new_license);
        }
    }
    
    Ok(license_db)
}