use std::collections::HashMap;
use parser::{
    NewCopyleftParser,
    GenericLicenseParser,
    DefaultCopyleftStrategy, 
    StrictCopyleftStrategy, 
    PermissiveCopyleftStrategy,
    SimpleCopyleftStrength,
    GenericLicense,
    CopyleftAnalysisStrategy,
    CopyleftStrength,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== SimpleCopyleftStrength Usage Examples in Refactored Architecture ===\n");

    // Create license database using SimpleCopyleftStrength
    let mut simple_license_db = HashMap::new();
    
    simple_license_db.insert("mit".to_string(), GenericLicense {
        id: "MIT".to_string(),
        name: "MIT License".to_string(),
        copyleft_strength: SimpleCopyleftStrength::Attribution,
    });
    
    simple_license_db.insert("gpl-3.0".to_string(), GenericLicense {
        id: "GPL-3.0".to_string(),
        name: "GNU General Public License v3.0".to_string(),
        copyleft_strength: SimpleCopyleftStrength::Copyleft,
    });
    
    simple_license_db.insert("lgpl-3.0".to_string(), GenericLicense {
        id: "LGPL-3.0".to_string(),
        name: "GNU Lesser General Public License v3.0".to_string(),
        copyleft_strength: SimpleCopyleftStrength::ShareAlike,
    });

    simple_license_db.insert("cc0-1.0".to_string(), GenericLicense {
        id: "CC0-1.0".to_string(),
        name: "Creative Commons Zero v1.0 Universal".to_string(),
        copyleft_strength: SimpleCopyleftStrength::Free,
    });

    simple_license_db.insert("proprietary".to_string(), GenericLicense {
        id: "Proprietary".to_string(),
        name: "Proprietary License".to_string(),
        copyleft_strength: SimpleCopyleftStrength::Restricted,
    });

    // Example 1: Using SimpleCopyleftStrength with default strategy
    println!("1. SimpleCopyleftStrength + Default Strategy:");
    let simple_default_parser = GenericLicenseParser::with_database(
        DefaultCopyleftStrategy,
        simple_license_db.clone()
    );
    
    let expression1 = "MIT OR GPL-3.0";
    let analysis1 = simple_default_parser.analyze(expression1);
    println!("Expression: {}", expression1);
    println!("Risk Level: {}", analysis1.risk_level);
    if let Some(recommended) = &analysis1.recommended_choice {
        println!("Recommended Choice: {} ({})", recommended.id, recommended.copyleft_strength);
        println!("Description: {}", recommended.copyleft_strength.description());
    }
    println!("Possible Licenses:");
    for license in &analysis1.possible_licenses {
        println!("  - {} (Risk Level: {})", license.id, license.copyleft_strength.risk_order());
    }
    println!();

    // Example 2: Using SimpleCopyleftStrength with strict strategy
    println!("2. SimpleCopyleftStrength + Strict Strategy:");
    let simple_strict_parser = GenericLicenseParser::with_database(
        StrictCopyleftStrategy,
        simple_license_db.clone()
    );
    
    let expression2 = "MIT AND LGPL-3.0";
    let analysis2 = simple_strict_parser.analyze(expression2);
    println!("Expression: {}", expression2);
    println!("Risk Level: {}", analysis2.risk_level);
    println!("Number of Possible Licenses: {}", analysis2.possible_licenses.len());
    for license in &analysis2.possible_licenses {
        println!("  - {} ({}) - Risk Level: {}", 
                 license.id, 
                 license.copyleft_strength.description(),
                 license.copyleft_strength.risk_order());
    }
    println!();

    // Example 3: Demonstrate SimpleCopyleftStrength's simplified classification
    println!("3. SimpleCopyleftStrength's 5-Level Classification System:");
    let all_strengths = vec![
        SimpleCopyleftStrength::Free,
        SimpleCopyleftStrength::Attribution,
        SimpleCopyleftStrength::ShareAlike,
        SimpleCopyleftStrength::Copyleft,
        SimpleCopyleftStrength::Restricted,
    ];
    
    for strength in all_strengths {
        println!("  {} (Risk Level: {}) - {}", 
                 strength, 
                 strength.risk_order(), 
                 strength.description());
    }
    println!();

    // Example 4: Custom strategy specifically for SimpleCopyleftStrength
    println!("4. Custom Strategy for SimpleCopyleftStrength:");
    
    struct SimpleStrengthStrategy;
    
    impl CopyleftAnalysisStrategy<SimpleCopyleftStrength> for SimpleStrengthStrategy {
        fn are_licenses_compatible(&self, a: &GenericLicense<SimpleCopyleftStrength>, b: &GenericLicense<SimpleCopyleftStrength>) -> bool {
            // Simplified compatibility rule: compatible as long as neither is Restricted
            !matches!(a.copyleft_strength, SimpleCopyleftStrength::Restricted) &&
            !matches!(b.copyleft_strength, SimpleCopyleftStrength::Restricted)
        }
        
        fn choose_stronger_license(&self, a: &GenericLicense<SimpleCopyleftStrength>, b: &GenericLicense<SimpleCopyleftStrength>) -> GenericLicense<SimpleCopyleftStrength> {
            if a.copyleft_strength.risk_order() >= b.copyleft_strength.risk_order() {
                a.clone()
            } else {
                b.clone()
            }
        }
        
        fn find_strongest_copyleft(&self, licenses: &[GenericLicense<SimpleCopyleftStrength>]) -> Option<SimpleCopyleftStrength> {
            licenses.iter()
                .map(|l| &l.copyleft_strength)
                .max_by_key(|s| s.risk_order())
                .cloned()
        }
        
        fn choose_recommended_license(&self, licenses: &[GenericLicense<SimpleCopyleftStrength>]) -> Option<GenericLicense<SimpleCopyleftStrength>> {
            // Recommend the license with the lowest risk
            licenses.iter()
                .min_by_key(|l| l.copyleft_strength.risk_order())
                .cloned()
        }
        
        fn check_specific_compatibility(&self, a: &GenericLicense<SimpleCopyleftStrength>, b: &GenericLicense<SimpleCopyleftStrength>) -> bool {
            // Simplified specific compatibility check
            match (&a.copyleft_strength, &b.copyleft_strength) {
                (SimpleCopyleftStrength::Free, _) | (_, SimpleCopyleftStrength::Free) => true,
                (SimpleCopyleftStrength::Attribution, SimpleCopyleftStrength::Attribution) => true,
                (SimpleCopyleftStrength::ShareAlike, SimpleCopyleftStrength::Copyleft) |
                (SimpleCopyleftStrength::Copyleft, SimpleCopyleftStrength::ShareAlike) => true,
                _ => false,
            }
        }
        
        fn same_license_family(&self, id1: &str, id2: &str) -> bool {
            // Simplified family matching
            id1 == id2
        }
    }
    
    let custom_simple_parser = GenericLicenseParser::with_database(
        SimpleStrengthStrategy,
        simple_license_db.clone()
    );
    
    let expression4 = "CC0-1.0 AND MIT";
    let analysis4 = custom_simple_parser.analyze(expression4);
    println!("Expression: {}", expression4);
    println!("Custom Strategy Results:");
    println!("  Possible Licenses: {}", analysis4.possible_licenses.len());
    if let Some(recommended) = &analysis4.recommended_choice {
        println!("  Recommended Choice: {} ({})", recommended.id, recommended.copyleft_strength.description());
    }
    println!();

    // Example 5: Compare classification results of different strength types
    println!("5. Comparison of Different Strength Type Classifications:");
    let test_categories = vec!["Permissive", "Copyleft Limited", "Copyleft", "Commercial"];
    
    for category in test_categories {
        println!("  License Category: {}", category);
        
        if let Some(simple) = SimpleCopyleftStrength::from_category(category) {
            println!("    SimpleCopyleftStrength: {} (Risk: {})", 
                     simple.description(), simple.risk_order());
        }
        
        // Compare with NewCopyleftStrength (if needed)
        use parser::NewCopyleftStrength;
        if let Some(new) = NewCopyleftStrength::from_category(category) {
            println!("    NewCopyleftStrength: {} (Risk: {})", 
                     new.description(), new.risk_order());
        }
        println!();
    }

    println!("=== SimpleCopyleftStrength Advantages ===");
    println!("1. Simplified Classification: Only 5 categories, easier to understand and use");
    println!("2. Clear Mapping: Each category has clear meaning and risk level");
    println!("3. Compatibility: Fully compatible with the new strategy system architecture");
    println!("4. Use Cases: Suitable for simple applications that don't need fine-grained classification");

    Ok(())
}