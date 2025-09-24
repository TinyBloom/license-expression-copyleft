use parser::{
    DatabaseConfig, GenericLicenseExpressionParser, 
    NewCopyleftStrength, SimpleCopyleftStrength, EnterpriseCopyleftStrength,
    JsonFileProvider, LicenseDatabaseProvider
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Example 1: Using the original NewCopyleftStrength with JSON file
    println!("=== Example 1: Original NewCopyleftStrength ===");
    let config = DatabaseConfig::JsonFile { 
        path: "index.json".to_string() 
    };
    
    let parser = GenericLicenseExpressionParser::<NewCopyleftStrength>::new(&config)?;
    let analysis = parser.analyze("MIT OR GPL-2.0");
    println!("{}", analysis);
    
    // Example 2: Using SimpleCopyleftStrength
    println!("\n=== Example 2: SimpleCopyleftStrength ===");
    let simple_parser = GenericLicenseExpressionParser::<SimpleCopyleftStrength>::new(&config)?;
    let simple_analysis = simple_parser.analyze("MIT OR GPL-2.0");
    println!("{}", simple_analysis);
    
    // Example 3: Using EnterpriseCopyleftStrength
    println!("\n=== Example 3: EnterpriseCopyleftStrength ===");
    let enterprise_parser = GenericLicenseExpressionParser::<EnterpriseCopyleftStrength>::new(&config)?;
    let enterprise_analysis = enterprise_parser.analyze("MIT OR GPL-2.0");
    println!("{}", enterprise_analysis);
    
    // Example 4: Using multiple database sources with fallback
    println!("\n=== Example 4: Multiple Database Sources ===");
    let multi_config = DatabaseConfig::Multiple {
        configs: vec![
            DatabaseConfig::JsonFile { path: "primary.json".to_string() },
            DatabaseConfig::JsonFile { path: "index.json".to_string() }, // fallback
        ]
    };
    
    let multi_parser = GenericLicenseExpressionParser::<NewCopyleftStrength>::new(&multi_config);
    match multi_parser {
        Ok(parser) => {
            let analysis = parser.analyze("Apache-2.0 AND MIT");
            println!("{}", analysis);
        }
        Err(e) => println!("Failed to create parser with multiple sources: {}", e),
    }
    
    // Example 5: Using a custom provider directly
    println!("\n=== Example 5: Custom Provider ===");
    let provider = JsonFileProvider::<NewCopyleftStrength>::new("index.json".to_string());
    let custom_parser = GenericLicenseExpressionParser::with_provider(provider)?;
    let custom_analysis = custom_parser.analyze("BSD-3-Clause");
    println!("{}", custom_analysis);
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_different_strength_types() {
        let config = DatabaseConfig::JsonFile { 
            path: "index.json".to_string() 
        };
        
        // Test that we can create parsers with different strength types
        let _new_parser = GenericLicenseExpressionParser::<NewCopyleftStrength>::new(&config);
        let _simple_parser = GenericLicenseExpressionParser::<SimpleCopyleftStrength>::new(&config);
        let _enterprise_parser = GenericLicenseExpressionParser::<EnterpriseCopyleftStrength>::new(&config);
    }
    
    #[test]
    fn test_strength_conversions() {
        // Test that different strength types handle the same categories differently
        assert_eq!(
            NewCopyleftStrength::from_category("Permissive"),
            Some(NewCopyleftStrength::Permissive)
        );
        
        assert_eq!(
            SimpleCopyleftStrength::from_category("Permissive"),
            Some(SimpleCopyleftStrength::Attribution)
        );
        
        assert_eq!(
            EnterpriseCopyleftStrength::from_category("Permissive"),
            Some(EnterpriseCopyleftStrength::EnterpriseSafe)
        );
    }
}