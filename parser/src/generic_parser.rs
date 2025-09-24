use std::collections::HashMap;
use log;
use crate::models::{CopyleftStrength, GenericLicense, SpdxExpr, RiskLevel, LicenseAnalysis, LicenseDatabaseProvider, DatabaseConfig};
use crate::database_providers::{DatabaseError, create_provider};

/// Generic license expression parser that works with any copyleft strength type
#[derive(Debug)]
pub struct GenericLicenseExpressionParser<T: CopyleftStrength> {
    license_db: HashMap<String, GenericLicense<T>>,
}

impl<T: CopyleftStrength + Clone + std::fmt::Display + 'static> GenericLicenseExpressionParser<T> {
    /// Create a new parser with the specified database configuration
    pub fn new(config: &DatabaseConfig) -> Result<Self, DatabaseError> {
        let provider = create_provider::<T>(config)?;
        let license_db = provider.load_licenses()?;
        
        Ok(GenericLicenseExpressionParser { license_db })
    }
    
    /// Create a new parser with a custom provider
    pub fn with_provider<P>(provider: P) -> Result<Self, P::Error> 
    where 
        P: LicenseDatabaseProvider<T>,
    {
        let license_db = provider.load_licenses()?;
        Ok(GenericLicenseExpressionParser { license_db })
    }

    pub fn parse(&self, expression: &str) -> Result<SpdxExpr, String> {
        let tokens = self.tokenize(expression)?;
        self.parse_or_expression(&tokens, &mut 0)
    }

    fn tokenize(&self, expression: &str) -> Result<Vec<String>, String> {
        let mut tokens = Vec::new();
        let mut current_token = String::new();
        let mut paren_depth = 0;

        for ch in expression.chars() {
            match ch {
                '(' => {
                    if !current_token.is_empty() {
                        tokens.push(current_token.clone());
                        current_token.clear();
                    }
                    tokens.push(ch.to_string());
                    paren_depth += 1;
                }
                ')' => {
                    if !current_token.is_empty() {
                        tokens.push(current_token.clone());
                        current_token.clear();
                    }
                    tokens.push(ch.to_string());
                    paren_depth -= 1;
                }
                ' ' | '\t' | '\n' => {
                    if !current_token.is_empty() {
                        tokens.push(current_token.clone());
                        current_token.clear();
                    }
                }
                _ => {
                    current_token.push(ch);
                }
            }
        }

        if !current_token.is_empty() {
            tokens.push(current_token);
        }

        if paren_depth != 0 {
            return Err("Mismatched parentheses".to_string());
        }

        Ok(tokens)
    }

    fn parse_or_expression(&self, tokens: &[String], pos: &mut usize) -> Result<SpdxExpr, String> {
        let mut left = self.parse_and_expression(tokens, pos)?;

        while *pos < tokens.len() && tokens[*pos].to_uppercase() == "OR" {
            *pos += 1; // consume OR
            let right = self.parse_and_expression(tokens, pos)?;
            left = SpdxExpr::Or(Box::new(left), Box::new(right));
        }

        Ok(left)
    }

    fn parse_and_expression(&self, tokens: &[String], pos: &mut usize) -> Result<SpdxExpr, String> {
        let mut left = self.parse_with_expression(tokens, pos)?;

        while *pos < tokens.len() && tokens[*pos].to_uppercase() == "AND" {
            *pos += 1; // consume AND
            let right = self.parse_with_expression(tokens, pos)?;
            left = SpdxExpr::And(Box::new(left), Box::new(right));
        }

        Ok(left)
    }

    fn parse_with_expression(&self, tokens: &[String], pos: &mut usize) -> Result<SpdxExpr, String> {
        let mut left = self.parse_primary(tokens, pos)?;

        while *pos < tokens.len() && tokens[*pos].to_uppercase() == "WITH" {
            *pos += 1; // consume WITH
            if *pos >= tokens.len() {
                return Err("Expected exception after WITH".to_string());
            }
            let exception = tokens[*pos].clone();
            *pos += 1;
            left = SpdxExpr::With(Box::new(left), exception);
        }

        Ok(left)
    }

    fn parse_primary(&self, tokens: &[String], pos: &mut usize) -> Result<SpdxExpr, String> {
        if *pos >= tokens.len() {
            return Err("Unexpected end of expression".to_string());
        }

        if tokens[*pos] == "(" {
            *pos += 1; // consume (
            let expr = self.parse_or_expression(tokens, pos)?;
            if *pos >= tokens.len() || tokens[*pos] != ")" {
                return Err("Expected closing parenthesis".to_string());
            }
            *pos += 1; // consume )
            Ok(expr)
        } else {
            let license_id = tokens[*pos].clone();
            *pos += 1;
            Ok(SpdxExpr::License(license_id))
        }
    }

    pub fn analyze(&self, expression: &str) -> LicenseAnalysis<T> {
        let parsed = match self.parse(expression) {
            Ok(expr) => Some(expr),
            Err(er) => {
                log::error!("Failed to parse license expression: {}", er);
                None
            },
        };

        let possible_licenses = if let Some(ref expr) = parsed {
            self.evaluate_expression(expr)
        } else {
            Vec::new()
        };

        let strongest_copyleft = self.find_strongest_copyleft(&possible_licenses);
        let recommended_choice = self.choose_recommended_license(&possible_licenses);
        let risk_level = self.assess_risk_level(&strongest_copyleft, &possible_licenses);
        let compliance_notes = self.generate_compliance_notes(&possible_licenses, &recommended_choice);
        let conflicts = self.find_conflicts(&possible_licenses);

        LicenseAnalysis {
            original_expression: expression.to_string(),
            parsed_expression: parsed,
            possible_licenses,
            strongest_copyleft,
            recommended_choice,
            risk_level,
            compliance_notes,
            conflicts,
        }
    }

    fn evaluate_expression(&self, expr: &SpdxExpr) -> Vec<GenericLicense<T>> {
        match expr {
            SpdxExpr::License(id) => {
                let lowercase_id = id.to_lowercase();
                if let Some(license) = self.license_db.get(&lowercase_id) {
                    vec![license.clone()]
                } else {
                    // Handle unknown licenses - create a default with the most restrictive strength
                    // This requires a way to create a default "unknown" strength
                    vec![]
                }
            }
            SpdxExpr::Or(left, right) => {
                let mut result = self.evaluate_expression(left);
                result.extend(self.evaluate_expression(right));
                result
            }
            SpdxExpr::And(left, right) => {
                let left_licenses = self.evaluate_expression(left);
                let right_licenses = self.evaluate_expression(right);
                self.find_compatible_licenses(&left_licenses, &right_licenses)
            }
            SpdxExpr::With(license_expr, _exception) => {
                // For now, treat WITH expressions as the base license
                self.evaluate_expression(license_expr)
            }
        }
    }

    fn find_compatible_licenses(&self, left: &[GenericLicense<T>], right: &[GenericLicense<T>]) -> Vec<GenericLicense<T>> {
        let mut compatible = Vec::new();

        for left_lic in left {
            for right_lic in right {
                if self.are_licenses_compatible(left_lic, right_lic) {
                    let stronger = self.choose_stronger_license(left_lic, right_lic);
                    if !compatible.iter().any(|l: &GenericLicense<T>| l.id == stronger.id) {
                        compatible.push(stronger);
                    }
                }
            }
        }

        // If no compatible licenses found, return the stronger of all combinations
        if compatible.is_empty() {
            for left_lic in left {
                for right_lic in right {
                    let stronger = self.choose_stronger_license(left_lic, right_lic);
                    if !compatible.iter().any(|l: &GenericLicense<T>| l.id == stronger.id) {
                        compatible.push(stronger);
                    }
                }
            }
        }

        compatible
    }

    fn are_licenses_compatible(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> bool {
        // Basic compatibility based on risk order
        let a_risk = a.copyleft_strength.risk_order();
        let b_risk = b.copyleft_strength.risk_order();
        
        // Same license is always compatible
        if a.id == b.id {
            return true;
        }
        
        // Low risk licenses (1-3) are generally compatible with everything
        if a_risk <= 3 || b_risk <= 3 {
            return true;
        }
        
        // Medium risk licenses (4-7) have limited compatibility
        if a_risk <= 7 && b_risk <= 7 {
            return true;
        }
        
        // High risk licenses (8+) are generally incompatible
        false
    }

    fn choose_stronger_license(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> GenericLicense<T> {
        let a_strength = a.copyleft_strength.risk_order();
        let b_strength = b.copyleft_strength.risk_order();

        if a_strength >= b_strength {
            a.clone()
        } else {
            b.clone()
        }
    }

    fn find_strongest_copyleft(&self, licenses: &[GenericLicense<T>]) -> Option<T> {
        licenses.iter()
            .map(|l| &l.copyleft_strength)
            .max_by_key(|s| s.risk_order())
            .cloned()
    }

    fn choose_recommended_license(&self, licenses: &[GenericLicense<T>]) -> Option<GenericLicense<T>> {
        if licenses.is_empty() {
            return None;
        }

        // Prefer licenses with lower risk order (safer)
        let mut sorted_licenses = licenses.to_vec();
        sorted_licenses.sort_by_key(|l| l.copyleft_strength.risk_order());

        sorted_licenses.into_iter().next()
    }

    fn assess_risk_level(&self, strongest: &Option<T>, licenses: &[GenericLicense<T>]) -> RiskLevel {
        if licenses.is_empty() {
            return RiskLevel::Critical;
        }

        match strongest {
            Some(s) => match s.risk_order() {
                1..=3 => RiskLevel::Low,
                4..=6 => RiskLevel::Medium,
                7..=9 => RiskLevel::High,
                10.. => RiskLevel::Critical,
                _ => RiskLevel::Unknown,
            },
            None => RiskLevel::Unknown,
        }
    }

    fn generate_compliance_notes(&self, licenses: &[GenericLicense<T>], recommended: &Option<GenericLicense<T>>) -> Vec<String> {
        let mut notes = Vec::new();

        if licenses.is_empty() {
            notes.push("No compatible licenses found - this is a licensing conflict!".to_string());
            return notes;
        }

        if let Some(rec) = recommended {
            notes.push(format!("Recommended license choice: {}", rec.id));
            notes.push(format!("License type: {}", rec.copyleft_strength.description()));
        }

        if licenses.len() > 1 {
            let alternatives: Vec<String> = licenses.iter()
                .filter(|l| Some(*l) != recommended.as_ref())
                .map(|l| l.id.clone())
                .collect();

            if !alternatives.is_empty() {
                notes.push(format!("Alternative licenses available: {}", alternatives.join(", ")));
            }
        }

        notes
    }

    fn find_conflicts(&self, licenses: &[GenericLicense<T>]) -> Vec<String> {
        let mut conflicts = Vec::new();

        if licenses.is_empty() {
            conflicts.push("Complete licensing conflict - no compatible licenses found".to_string());
        }

        conflicts
    }
}