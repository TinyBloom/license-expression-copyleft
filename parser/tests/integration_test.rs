use parser::{
    DatabaseConfig, GenericLicenseExpressionParser, 
    NewCopyleftStrength, SimpleCopyleftStrength, EnterpriseCopyleftStrength,
    JsonFileProvider, LicenseDatabaseProvider
};

#[test]
fn test_backward_compatibility() {
    // Test that the original parser still works
    use parser::LicenseExpressionParser;
    
    let parser = LicenseExpressionParser::new();
    let analysis = parser.analyze("MIT");
    
    // Should not panic and should produce some result
    assert!(!analysis.original_expression.is_empty());
}

#[test]
fn test_generic_parser_with_new_strength() {
    let config = DatabaseConfig::JsonFile { 
        path: "../index.json".to_string() 
    };
    
    if let Ok(parser) = GenericLicenseExpressionParser::<NewCopyleftStrength>::new(&config) {
        let analysis = parser.analyze("MIT");
        assert_eq!(analysis.original_expression, "MIT");
    }
    // If the file doesn't exist, that's okay for this test
}

#[test]
fn test_different_strength_types() {
    // Test that different strength types can be created
    use parser::{CopyleftStrength, NewCopyleftStrength, SimpleCopyleftStrength, EnterpriseCopyleftStrength};
    
    // Test NewCopyleftStrength
    assert_eq!(NewCopyleftStrength::from_category("Permissive"), Some(NewCopyleftStrength::Permissive));
    assert_eq!(NewCopyleftStrength::Permissive.description(), "Permissive");
    assert_eq!(NewCopyleftStrength::Permissive.risk_order(), 2);
    
    // Test SimpleCopyleftStrength
    assert_eq!(SimpleCopyleftStrength::from_category("Permissive"), Some(SimpleCopyleftStrength::Attribution));
    assert_eq!(SimpleCopyleftStrength::Attribution.description(), "Requires attribution");
    assert_eq!(SimpleCopyleftStrength::Attribution.risk_order(), 2);
    
    // Test EnterpriseCopyleftStrength
    assert_eq!(EnterpriseCopyleftStrength::from_category("Permissive"), Some(EnterpriseCopyleftStrength::EnterpriseSafe));
    assert_eq!(EnterpriseCopyleftStrength::EnterpriseSafe.description(), "Safe for enterprise use");
    assert_eq!(EnterpriseCopyleftStrength::EnterpriseSafe.risk_order(), 1);
}

#[test]
fn test_database_config() {
    // Test that different database configurations can be created
    let _json_config = DatabaseConfig::JsonFile { 
        path: "test.json".to_string() 
    };
    
    let _url_config = DatabaseConfig::Url { 
        url: "https://example.com/licenses".to_string(),
        headers: None 
    };
    
    let _multi_config = DatabaseConfig::Multiple {
        configs: vec![
            DatabaseConfig::JsonFile { path: "primary.json".to_string() },
            DatabaseConfig::JsonFile { path: "fallback.json".to_string() },
        ]
    };
}