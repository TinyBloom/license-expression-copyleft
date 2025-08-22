use crate::models::CopyleftStrength;

/// Alternative copyleft strength definition - simplified version
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SimpleCopyleftStrength {
    /// No restrictions
    Free,
    /// Requires attribution
    Attribution,
    /// Requires sharing modifications
    ShareAlike,
    /// Requires sharing entire work
    Copyleft,
    /// Commercial or proprietary
    Restricted,
}

impl CopyleftStrength for SimpleCopyleftStrength {
    fn risk_order(&self) -> u8 {
        match self {
            SimpleCopyleftStrength::Free => 1,
            SimpleCopyleftStrength::Attribution => 2,
            SimpleCopyleftStrength::ShareAlike => 3,
            SimpleCopyleftStrength::Copyleft => 4,
            SimpleCopyleftStrength::Restricted => 5,
        }
    }
    
    fn description(&self) -> &'static str {
        match self {
            SimpleCopyleftStrength::Free => "Free to use without restrictions",
            SimpleCopyleftStrength::Attribution => "Requires attribution",
            SimpleCopyleftStrength::ShareAlike => "Requires sharing modifications",
            SimpleCopyleftStrength::Copyleft => "Requires sharing entire work",
            SimpleCopyleftStrength::Restricted => "Commercial or proprietary restrictions",
        }
    }
    
    fn from_category(category: &str) -> Option<Self> {
        match category {
            "Public Domain" => Some(SimpleCopyleftStrength::Free),
            "Permissive" => Some(SimpleCopyleftStrength::Attribution),
            "Copyleft Limited" => Some(SimpleCopyleftStrength::ShareAlike),
            "Copyleft" => Some(SimpleCopyleftStrength::Copyleft),
            "Commercial" | "Proprietary Free" | "Unstated License" => Some(SimpleCopyleftStrength::Restricted),
            _ => None,
        }
    }
}

/// Enterprise-focused copyleft strength definition
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EnterpriseCopyleftStrength {
    /// Safe for enterprise use
    EnterpriseSafe,
    /// Requires legal review
    RequiresReview,
    /// Requires compliance measures
    RequiresCompliance,
    /// High risk - avoid
    HighRisk,
    /// Prohibited
    Prohibited,
}

impl CopyleftStrength for EnterpriseCopyleftStrength {
    fn risk_order(&self) -> u8 {
        match self {
            EnterpriseCopyleftStrength::EnterpriseSafe => 1,
            EnterpriseCopyleftStrength::RequiresReview => 2,
            EnterpriseCopyleftStrength::RequiresCompliance => 3,
            EnterpriseCopyleftStrength::HighRisk => 4,
            EnterpriseCopyleftStrength::Prohibited => 5,
        }
    }
    
    fn description(&self) -> &'static str {
        match self {
            EnterpriseCopyleftStrength::EnterpriseSafe => "Safe for enterprise use",
            EnterpriseCopyleftStrength::RequiresReview => "Requires legal review",
            EnterpriseCopyleftStrength::RequiresCompliance => "Requires compliance measures",
            EnterpriseCopyleftStrength::HighRisk => "High risk - avoid if possible",
            EnterpriseCopyleftStrength::Prohibited => "Prohibited for enterprise use",
        }
    }
    
    fn from_category(category: &str) -> Option<Self> {
        match category {
            "Public Domain" | "Permissive" => Some(EnterpriseCopyleftStrength::EnterpriseSafe),
            "CLA" | "Patent License" => Some(EnterpriseCopyleftStrength::RequiresReview),
            "Copyleft Limited" | "Free Restricted" => Some(EnterpriseCopyleftStrength::RequiresCompliance),
            "Copyleft" | "Source-available" => Some(EnterpriseCopyleftStrength::HighRisk),
            "Commercial" | "Unstated License" => Some(EnterpriseCopyleftStrength::Prohibited),
            _ => None,
        }
    }
}

impl std::fmt::Display for SimpleCopyleftStrength {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::fmt::Display for EnterpriseCopyleftStrength {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}