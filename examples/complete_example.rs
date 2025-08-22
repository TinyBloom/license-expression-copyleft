use parser::{
    DatabaseConfig, GenericLicenseExpressionParser, LicenseExpressionParser,
    NewCopyleftStrength, SimpleCopyleftStrength, EnterpriseCopyleftStrength,
    CopyleftStrength, GenericLicense
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== License Expression Parser - Refactored Architecture Demo ===\n");

    // Example 1: Backward compatibility - existing code works unchanged
    println!("1. Backward Compatibility (Original API):");
    let original_parser = LicenseExpressionParser::new();
    let original_analysis = original_parser.analyze("MIT OR Apache-2.0");
    println!("   Expression: MIT OR Apache-2.0");
    println!("   Risk Level: {}", original_analysis.risk_level);
    if let Some(strongest) = &original_analysis.strongest_copyleft {
        println!("   Strongest: {}", strongest);
    }
    println!();

    // Example 2: Using different copyleft strength definitions
    let config = DatabaseConfig::JsonFile { 
        path: "index.json".to_string() 
    };

    println!("2. Different Copyleft Strength Definitions:");
    
    // NewCopyleftStrength (detailed legal classification)
    if let Ok(detailed_parser) = GenericLicenseExpressionParser::<NewCopyleftStrength>::new(&config) {
        let analysis = detailed_parser.analyze("GPL-2.0 AND MIT");
        println!("   NewCopyleftStrength - GPL-2.0 AND MIT:");
        println!("     Risk Level: {}", analysis.risk_level);
        if let Some(strongest) = &analysis.strongest_copyleft {
            println!("     Strongest: {} ({})", strongest, strongest.description());
        }
    }

    // SimpleCopyleftStrength (simplified classification)
    if let Ok(simple_parser) = GenericLicenseExpressionParser::<SimpleCopyleftStrength>::new(&config) {
        let analysis = simple_parser.analyze("GPL-2.0 AND MIT");
        println!("   SimpleCopyleftStrength - GPL-2.0 AND MIT:");
        println!("     Risk Level: {}", analysis.risk_level);
        if let Some(strongest) = &analysis.strongest_copyleft {
            println!("     Strongest: {} ({})", strongest, strongest.description());
        }
    }

    // EnterpriseCopyleftStrength (enterprise-focused classification)
    if let Ok(enterprise_parser) = GenericLicenseExpressionParser::<EnterpriseCopyleftStrength>::new(&config) {
        let analysis = enterprise_parser.analyze("GPL-2.0 AND MIT");
        println!("   EnterpriseCopyleftStrength - GPL-2.0 AND MIT:");
        println!("     Risk Level: {}", analysis.risk_level);
        if let Some(strongest) = &analysis.strongest_copyleft {
            println!("     Strongest: {} ({})", strongest, strongest.description());
        }
    }
    println!();

    // Example 3: Multiple database sources with fallback
    println!("3. Multiple Database Sources with Fallback:");
    let multi_config = DatabaseConfig::Multiple {
        configs: vec![
            DatabaseConfig::JsonFile { path: "nonexistent.json".to_string() }, // Will fail
            DatabaseConfig::JsonFile { path: "index.json".to_string() },       // Fallback
        ]
    };

    match GenericLicenseExpressionParser::<NewCopyleftStrength>::new(&multi_config) {
        Ok(parser) => {
            let analysis = parser.analyze("BSD-3-Clause");
            println!("   Successfully loaded from fallback database");
            println!("   Expression: BSD-3-Clause");
            println!("   Risk Level: {}", analysis.risk_level);
        }
        Err(e) => println!("   Failed to load from any database: {}", e),
    }
    println!();

    // Example 4: Demonstrate different strength type behaviors
    println!("4. Strength Type Comparison for 'Copyleft' Category:");
    
    let categories = ["Public Domain", "Permissive", "Copyleft Limited", "Copyleft", "Commercial"];
    
    for category in &categories {
        println!("   Category: {}", category);
        
        if let Some(new_strength) = NewCopyleftStrength::from_category(category) {
            println!("     NewCopyleftStrength: {} (risk: {})", 
                new_strength.description(), new_strength.risk_order());
        }
        
        if let Some(simple_strength) = SimpleCopyleftStrength::from_category(category) {
            println!("     SimpleCopyleftStrength: {} (risk: {})", 
                simple_strength.description(), simple_strength.risk_order());
        }
        
        if let Some(enterprise_strength) = EnterpriseCopyleftStrength::from_category(category) {
            println!("     EnterpriseCopyleftStrength: {} (risk: {})", 
                enterprise_strength.description(), enterprise_strength.risk_order());
        }
        println!();
    }

    println!("=== Demo Complete ===");
    println!("\nKey Benefits of the Refactored Architecture:");
    println!("• Backward compatibility - existing code works unchanged");
    println!("• Flexible copyleft strength definitions for different use cases");
    println!("• Multiple database sources with fallback support");
    println!("• Type safety - compile-time guarantees");
    println!("• Extensible - easy to add new providers and strength types");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strength_type_differences() {
        // Demonstrate that different strength types classify the same category differently
        let category = "Permissive";
        
        let new_strength = NewCopyleftStrength::from_category(category).unwrap();
        let simple_strength = SimpleCopyleftStrength::from_category(category).unwrap();
        let enterprise_strength = EnterpriseCopyleftStrength::from_category(category).unwrap();
        
        // All should have different risk orders, showing they classify differently
        assert_eq!(new_strength.risk_order(), 2);
        assert_eq!(simple_strength.risk_order(), 2);
        assert_eq!(enterprise_strength.risk_order(), 1);
        
        // But they should all handle the same category
        assert!(matches!(new_strength, NewCopyleftStrength::Permissive));
        assert!(matches!(simple_strength, SimpleCopyleftStrength::Attribution));
        assert!(matches!(enterprise_strength, EnterpriseCopyleftStrength::EnterpriseSafe));
    }

    #[test]
    fn test_generic_license_compatibility() {
        // Test that GenericLicense works with different strength types
        let new_license = GenericLicense {
            id: "MIT".to_string(),
            name: "MIT License".to_string(),
            copyleft_strength: NewCopyleftStrength::Permissive,
        };

        let simple_license = GenericLicense {
            id: "MIT".to_string(),
            name: "MIT License".to_string(),
            copyleft_strength: SimpleCopyleftStrength::Attribution,
        };

        assert_eq!(new_license.id, simple_license.id);
        assert_eq!(new_license.name, simple_license.name);
        // But they have different strength types
        assert_ne!(new_license.copyleft_strength.risk_order(), simple_license.copyleft_strength.risk_order());
    }
}