# License Expression Parser Refactoring Guide

This document describes the refactored architecture that supports multiple license databases and copyleft strength definitions.

## Overview

The refactored system provides:

1. **Multiple Database Sources**: Support for JSON files, databases, URLs, and fallback chains
2. **Pluggable Copyleft Strength Definitions**: Different organizations can define their own license classification systems
3. **Backward Compatibility**: Existing code continues to work unchanged
4. **Type Safety**: Generic types ensure compile-time safety when mixing different strength definitions

## Architecture

### Core Traits

#### `CopyleftStrength` Trait
```rust
pub trait CopyleftStrength: Clone + Debug + PartialEq + Eq + Hash {
    fn risk_order(&self) -> u8;
    fn description(&self) -> &'static str;
    fn from_category(category: &str) -> Option<Self>;
}
```

#### `LicenseDatabaseProvider` Trait
```rust
pub trait LicenseDatabaseProvider<T: CopyleftStrength> {
    type Error: Error + Send + Sync + 'static;
    fn load_licenses(&self) -> Result<HashMap<String, GenericLicense<T>>, Self::Error>;
}
```

### Database Providers

#### JSON File Provider
```rust
let provider = JsonFileProvider::<NewCopyleftStrength>::new("index.json".to_string());
```

#### URL Provider (Future)
```rust
let provider = UrlProvider::<NewCopyleftStrength>::new(
    "https://api.example.com/licenses".to_string(),
    Some(headers)
);
```

#### Multiple Provider (Fallback Chain)
```rust
let config = DatabaseConfig::Multiple {
    configs: vec![
        DatabaseConfig::JsonFile { path: "primary.json".to_string() },
        DatabaseConfig::JsonFile { path: "fallback.json".to_string() },
    ]
};
```

### Copyleft Strength Definitions

#### Original Definition (`NewCopyleftStrength`)
- Comprehensive 11-category system
- Detailed legal classifications
- Suitable for legal compliance analysis

#### Simplified Definition (`SimpleCopyleftStrength`)
- 5-category system: Free, Attribution, ShareAlike, Copyleft, Restricted
- Easier to understand and use
- Good for basic license compatibility checking

#### Enterprise Definition (`EnterpriseCopyleftStrength`)
- Risk-focused categories: EnterpriseSafe, RequiresReview, RequiresCompliance, HighRisk, Prohibited
- Tailored for enterprise compliance workflows
- Maps licenses to business risk levels

## Usage Examples

### Basic Usage (Backward Compatible)
```rust
use parser::LicenseExpressionParser;

let parser = LicenseExpressionParser::new();
let analysis = parser.analyze("MIT OR GPL-2.0");
println!("{}", analysis);
```

### Using Different Strength Definitions
```rust
use parser::{GenericLicenseExpressionParser, DatabaseConfig, SimpleCopyleftStrength};

let config = DatabaseConfig::JsonFile { path: "index.json".to_string() };
let parser = GenericLicenseExpressionParser::<SimpleCopyleftStrength>::new(&config)?;
let analysis = parser.analyze("MIT OR GPL-2.0");
```

### Using Multiple Database Sources
```rust
let config = DatabaseConfig::Multiple {
    configs: vec![
        DatabaseConfig::JsonFile { path: "primary.json".to_string() },
        DatabaseConfig::Url { 
            url: "https://api.licenses.com/db".to_string(),
            headers: None 
        },
        DatabaseConfig::JsonFile { path: "fallback.json".to_string() },
    ]
};
```

### Custom Provider
```rust
let provider = JsonFileProvider::<EnterpriseCopyleftStrength>::new("enterprise.json".to_string());
let parser = GenericLicenseExpressionParser::with_provider(provider)?;
```

## Migration Guide

### For Existing Code
No changes required - all existing APIs remain functional.

### For New Features
1. Use `GenericLicenseExpressionParser<T>` instead of `LicenseExpressionParser`
2. Choose appropriate copyleft strength definition for your use case
3. Configure database sources using `DatabaseConfig`

### Creating Custom Strength Definitions
```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CustomStrength {
    Safe,
    Caution,
    Dangerous,
}

impl CopyleftStrength for CustomStrength {
    fn risk_order(&self) -> u8 {
        match self {
            CustomStrength::Safe => 1,
            CustomStrength::Caution => 2,
            CustomStrength::Dangerous => 3,
        }
    }
    
    fn description(&self) -> &'static str {
        match self {
            CustomStrength::Safe => "Safe to use",
            CustomStrength::Caution => "Use with caution",
            CustomStrength::Dangerous => "Avoid if possible",
        }
    }
    
    fn from_category(category: &str) -> Option<Self> {
        match category {
            "Public Domain" | "Permissive" => Some(CustomStrength::Safe),
            "Copyleft Limited" => Some(CustomStrength::Caution),
            "Copyleft" | "Commercial" => Some(CustomStrength::Dangerous),
            _ => None,
        }
    }
}
```

## Benefits

1. **Flexibility**: Organizations can define license classifications that match their policies
2. **Extensibility**: Easy to add new database sources (SQL, NoSQL, APIs, etc.)
3. **Type Safety**: Compile-time guarantees prevent mixing incompatible strength definitions
4. **Performance**: Lazy loading and caching support
5. **Maintainability**: Clear separation of concerns between parsing, database access, and classification

## Future Enhancements

1. **Database Provider**: SQL database support with connection pooling
2. **Caching Layer**: Redis/Memcached support for performance
3. **API Provider**: REST/GraphQL API integration
4. **Configuration Files**: YAML/TOML configuration support
5. **Plugin System**: Dynamic loading of custom providers and strength definitions