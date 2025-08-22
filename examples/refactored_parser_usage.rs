use std::collections::HashMap;
use parser::{
    NewCopyleftParser,
    DefaultCopyleftStrategy, 
    StrictCopyleftStrategy, 
    PermissiveCopyleftStrategy,
    NewCopyleftStrength,
    GenericLicense,
    CopyleftAnalysisStrategy,
    CopyleftStrength,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Refactored License Parser Usage Examples ===\n");

    // Create sample license database
    let mut license_db = HashMap::new();
    
    license_db.insert("mit".to_string(), GenericLicense {
        id: "MIT".to_string(),
        name: "MIT License".to_string(),
        copyleft_strength: NewCopyleftStrength::Permissive,
    });
    
    license_db.insert("gpl-3.0".to_string(), GenericLicense {
        id: "GPL-3.0".to_string(),
        name: "GNU General Public License v3.0".to_string(),
        copyleft_strength: NewCopyleftStrength::Copyleft,
    });
    
    license_db.insert("lgpl-3.0".to_string(), GenericLicense {
        id: "LGPL-3.0".to_string(),
        name: "GNU Lesser General Public License v3.0".to_string(),
        copyleft_strength: NewCopyleftStrength::CopyleftLimited,
    });

    // Example 1: Using default strategy parser
    println!("1. Default Strategy Parser:");
    let default_parser = NewCopyleftParser::new(
        DefaultCopyleftStrategy,
        license_db.clone()
    );
    
    let expression1 = "MIT OR GPL-3.0";
    let analysis1 = default_parser.analyze(expression1);
    println!("Expression: {}", expression1);
    println!("Risk Level: {}", analysis1.risk_level);
    if let Some(recommended) = &analysis1.recommended_choice {
        println!("Recommended Choice: {} ({})", recommended.id, recommended.copyleft_strength);
    }
    println!();

    // Example 2: Using strict strategy parser
    println!("2. Strict Strategy Parser:");
    let strict_parser = NewCopyleftParser::new(
        StrictCopyleftStrategy,
        license_db.clone()
    );
    
    let expression2 = "MIT AND LGPL-3.0";
    let analysis2 = strict_parser.analyze(expression2);
    println!("Expression: {}", expression2);
    println!("Risk Level: {}", analysis2.risk_level);
    println!("Number of Possible Licenses: {}", analysis2.possible_licenses.len());
    for license in &analysis2.possible_licenses {
        println!("  - {} ({})", license.id, license.copyleft_strength);
    }
    println!();

    // Example 3: Using permissive strategy parser
    println!("3. Permissive Strategy Parser:");
    let permissive_parser = NewCopyleftParser::new(
        PermissiveCopyleftStrategy,
        license_db.clone()
    );
    
    let expression3 = "GPL-3.0 AND LGPL-3.0";
    let analysis3 = permissive_parser.analyze(expression3);
    println!("Expression: {}", expression3);
    println!("Risk Level: {}", analysis3.risk_level);
    println!("Compliance Notes:");
    for note in &analysis3.compliance_notes {
        println!("  - {}", note);
    }
    
    if !analysis3.conflicts.is_empty() {
        println!("Conflicts:");
        for conflict in &analysis3.conflicts {
            println!("  - {}", conflict);
        }
    }
    println!();

    // Example 4: Compare results from different strategies
    println!("4. Strategy Comparison - Expression: 'MIT AND GPL-3.0'");
    let complex_expression = "MIT AND GPL-3.0";
    
    let strategies = [
        ("Default Strategy", default_parser.analyze(complex_expression)),
        ("Strict Strategy", strict_parser.analyze(complex_expression)),
        ("Permissive Strategy", permissive_parser.analyze(complex_expression)),
    ];
    
    for (name, analysis) in strategies.iter() {
        println!("  {}: {} compatible licenses, Risk Level: {}", 
                 name, 
                 analysis.possible_licenses.len(), 
                 analysis.risk_level);
    }
    println!();

    // Example 5: Demonstrate how to create custom strategies
    println!("5. Custom Strategy Example:");
    
    // Create a custom strategy structure
    struct CustomStrategy;
    
    impl CopyleftAnalysisStrategy<NewCopyleftStrength> for CustomStrategy {
        fn are_licenses_compatible(&self, a: &GenericLicense<NewCopyleftStrength>, b: &GenericLicense<NewCopyleftStrength>) -> bool {
            // Custom compatibility logic: only allow licenses with the same risk level
            a.copyleft_strength.risk_order() == b.copyleft_strength.risk_order()
        }
        
        fn choose_stronger_license(&self, a: &GenericLicense<NewCopyleftStrength>, b: &GenericLicense<NewCopyleftStrength>) -> GenericLicense<NewCopyleftStrength> {
            // Always choose the license that comes first alphabetically
            if a.id <= b.id { a.clone() } else { b.clone() }
        }
        
        fn find_strongest_copyleft(&self, licenses: &[GenericLicense<NewCopyleftStrength>]) -> Option<NewCopyleftStrength> {
            licenses.iter()
                .map(|l| &l.copyleft_strength)
                .max_by_key(|s| s.risk_order())
                .cloned()
        }
        
        fn choose_recommended_license(&self, licenses: &[GenericLicense<NewCopyleftStrength>]) -> Option<GenericLicense<NewCopyleftStrength>> {
            // Recommend the license that comes first alphabetically
            licenses.iter().min_by_key(|l| &l.id).cloned()
        }
        
        fn check_specific_compatibility(&self, _a: &GenericLicense<NewCopyleftStrength>, _b: &GenericLicense<NewCopyleftStrength>) -> bool {
            false // Custom strategy: default to incompatible
        }
        
        fn same_license_family(&self, id1: &str, id2: &str) -> bool {
            // Simple family matching: only exact same IDs are considered same family
            id1 == id2
        }
    }
    
    let custom_parser = NewCopyleftParser::new(
        CustomStrategy,
        license_db.clone()
    );
    
    let custom_analysis = custom_parser.analyze("MIT OR GPL-3.0");
    println!("Custom Strategy Analysis Results:");
    println!("  Possible Licenses: {}", custom_analysis.possible_licenses.len());
    if let Some(recommended) = &custom_analysis.recommended_choice {
        println!("  Recommended Choice: {}", recommended.id);
    }

    println!("\n=== Refactoring Benefits ===");
    println!("1. Pluggable Strategies: Easy to switch between different compatibility analysis strategies");
    println!("2. Type Safety: Generic support for different license strength types");
    println!("3. Extensible: Can create custom strategies to meet specific needs");
    println!("4. Decoupled: Parsing logic separated from compatibility strategies, easier to test and maintain");
    println!("5. Reusable: Same parser core can work with different strategies");

    Ok(())
}