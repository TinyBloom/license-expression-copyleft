use crate::copyleft_strategy::{CopyleftAnalysisStrategy, DefaultCopyleftStrategy};
use crate::generic_license_parser::GenericLicenseParser;
use crate::license_database;
use crate::models::{LicenseAnalysis, NewCopyleftStrength, SpdxExpr};

/// Legacy license expression parser that maintains backward compatibility
/// while using the new refactored architecture internally
#[derive(Debug)]
pub struct LicenseExpressionParser {
    inner_parser: GenericLicenseParser<NewCopyleftStrength, DefaultCopyleftStrategy>,
}

impl LicenseExpressionParser {
    /// Create a new parser with default strategy
    pub fn new() -> Self {
        let license_db = license_database::load_licenses_from_json().unwrap_or_default();
        let strategy = DefaultCopyleftStrategy;

        LicenseExpressionParser {
            inner_parser: GenericLicenseParser::with_database(strategy, license_db),
        }
    }

    /// Create a parser with a custom strategy
    pub fn with_strategy<S: CopyleftAnalysisStrategy<NewCopyleftStrength>>(
        strategy: S,
    ) -> GenericLicenseParser<NewCopyleftStrength, S> {
        let license_db = license_database::load_licenses_from_json().unwrap_or_default();
        GenericLicenseParser::with_database(strategy, license_db)
    }

    /// Parse a license expression into an SPDX expression tree
    pub fn parse(&self, expression: &str) -> Result<SpdxExpr, String> {
        self.inner_parser.parse(expression)
    }

    /// Analyze a license expression and return comprehensive analysis
    pub fn analyze(&self, expression: &str) -> LicenseAnalysis {
        self.inner_parser.analyze(expression)
    }

    /// Get access to the underlying generic parser for advanced usage
    pub fn get_inner_parser(
        &self,
    ) -> &GenericLicenseParser<NewCopyleftStrength, DefaultCopyleftStrategy> {
        &self.inner_parser
    }
}

impl Default for LicenseExpressionParser {
    fn default() -> Self {
        Self::new()
    }
}
