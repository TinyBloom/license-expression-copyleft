use std::collections::HashMap;
use std::fmt;
use crate::models::{CopyleftStrength, GenericLicense, LicenseDatabaseProvider, DatabaseConfig};
use crate::license::License;

/// Custom error type for license database operations
#[derive(Debug)]
pub enum DatabaseError {
    FileReadError(String),
    JsonParseError(String),
    NetworkError(String),
    DatabaseError(String),
    ConfigurationError(String),
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DatabaseError::FileReadError(msg) => write!(f, "Failed to read file: {}", msg),
            DatabaseError::JsonParseError(msg) => write!(f, "Failed to parse JSON: {}", msg),
            DatabaseError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            DatabaseError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
            DatabaseError::ConfigurationError(msg) => write!(f, "Configuration error: {}", msg),
        }
    }
}

impl std::error::Error for DatabaseError {}

/// JSON file-based license database provider
pub struct JsonFileProvider<T: CopyleftStrength> {
    file_path: String,
    _phantom: std::marker::PhantomData<T>,
}

impl<T: CopyleftStrength> JsonFileProvider<T> {
    pub fn new(file_path: String) -> Self {
        Self {
            file_path,
            _phantom: std::marker::PhantomData,
        }
    }
}

impl<T: CopyleftStrength> LicenseDatabaseProvider<T> for JsonFileProvider<T> {
    type Error = DatabaseError;
    
    fn load_licenses(&self) -> Result<HashMap<String, GenericLicense<T>>, Self::Error> {
        use std::fs;
        
        // Read the JSON file
        let json_content = fs::read_to_string(&self.file_path)
            .map_err(|e| DatabaseError::FileReadError(e.to_string()))?;
        
        // Parse the JSON into a vector of License objects
        let licenses: Vec<License> = serde_json::from_str(&json_content)
            .map_err(|e| DatabaseError::JsonParseError(e.to_string()))?;
        
        let mut license_db = HashMap::new();
        
        for license in licenses {
            // Map category to copyleft strength
            if let Some(copyleft_strength) = T::from_category(&license.category) {
                let keys_to_insert = vec![
                    license.license_key.to_lowercase(),
                    license.spdx_license_key.as_ref().unwrap_or(&license.license_key).to_lowercase(),
                ];
                
                // Add primary keys
                for key in keys_to_insert {
                    let generic_license = GenericLicense {
                        id: key.clone(),
                        name: license.spdx_license_key
                            .as_ref()
                            .unwrap_or(&license.license_key)
                            .to_string(),
                        copyleft_strength: copyleft_strength.clone(),
                    };
                    license_db.insert(key, generic_license);
                }
                
                // Also add keys from other_spdx_license_keys if available
                for other_key in &license.other_spdx_license_keys {
                    let generic_license = GenericLicense {
                        id: other_key.to_lowercase(),
                        name: other_key.to_string(),
                        copyleft_strength: copyleft_strength.clone(),
                    };
                    license_db.insert(other_key.to_lowercase(), generic_license);
                }
            }
        }
        
        Ok(license_db)
    }
}

/// URL-based license database provider
#[allow(dead_code)]
pub struct UrlProvider<T: CopyleftStrength> {
    url: String,
    headers: Option<HashMap<String, String>>,
    _phantom: std::marker::PhantomData<T>,
}

impl<T: CopyleftStrength> UrlProvider<T> {
    pub fn new(url: String, headers: Option<HashMap<String, String>>) -> Self {
        Self {
            url,
            headers,
            _phantom: std::marker::PhantomData,
        }
    }
}

impl<T: CopyleftStrength> LicenseDatabaseProvider<T> for UrlProvider<T> {
    type Error = DatabaseError;
    
    fn load_licenses(&self) -> Result<HashMap<String, GenericLicense<T>>, Self::Error> {
        // For now, return an error as we'd need to add HTTP client dependencies
        // In a real implementation, you'd use reqwest or similar
        Err(DatabaseError::NetworkError("URL provider not implemented yet - requires HTTP client".to_string()))
    }
}

/// Multiple provider with fallback support
pub struct MultipleProvider<T: CopyleftStrength> {
    providers: Vec<Box<dyn LicenseDatabaseProvider<T, Error = DatabaseError>>>,
}

impl<T: CopyleftStrength> MultipleProvider<T> {
    pub fn new(providers: Vec<Box<dyn LicenseDatabaseProvider<T, Error = DatabaseError>>>) -> Self {
        Self { providers }
    }
}

impl<T: CopyleftStrength> LicenseDatabaseProvider<T> for MultipleProvider<T> {
    type Error = DatabaseError;
    
    fn load_licenses(&self) -> Result<HashMap<String, GenericLicense<T>>, Self::Error> {
        let mut last_error = DatabaseError::ConfigurationError("No providers configured".to_string());
        
        for provider in &self.providers {
            match provider.load_licenses() {
                Ok(licenses) => return Ok(licenses),
                Err(e) => last_error = e,
            }
        }
        
        Err(last_error)
    }
}

/// Factory function to create database providers from configuration
pub fn create_provider<T: CopyleftStrength + 'static>(
    config: &DatabaseConfig
) -> Result<Box<dyn LicenseDatabaseProvider<T, Error = DatabaseError>>, DatabaseError> {
    match config {
        DatabaseConfig::JsonFile { path } => {
            Ok(Box::new(JsonFileProvider::new(path.clone())))
        }
        DatabaseConfig::Url { url, headers } => {
            Ok(Box::new(UrlProvider::new(url.clone(), headers.clone())))
        }
        DatabaseConfig::Database { connection_string: _ } => {
            Err(DatabaseError::ConfigurationError("Database provider not implemented yet".to_string()))
        }
        DatabaseConfig::Multiple { configs } => {
            let mut providers = Vec::new();
            for config in configs {
                providers.push(create_provider(config)?);
            }
            Ok(Box::new(MultipleProvider::new(providers)))
        }
    }
}