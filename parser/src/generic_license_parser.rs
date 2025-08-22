use std::collections::HashMap;
use log;
use crate::models::{CopyleftStrength, GenericLicense, SpdxExpr, RiskLevel, LicenseAnalysis, LicenseDatabaseProvider};
use crate::copyleft_strategy::CopyleftAnalysisStrategy;

/// Generic license expression parser that can work with any copyleft strength type and strategy
#[derive(Debug)]
pub struct GenericLicenseParser<T: CopyleftStrength, S: CopyleftAnalysisStrategy<T>> {
    license_db: HashMap<String, GenericLicense<T>>,
    strategy: S,
    _phantom: std::marker::PhantomData<T>,
}

impl<T, S> GenericLicenseParser<T, S>
where
    T: CopyleftStrength + Clone + std::fmt::Display,
    S: CopyleftAnalysisStrategy<T>,
{
    /// Create a parser with an existing license database
    pub fn with_database(strategy: S, license_db: HashMap<String, GenericLicense<T>>) -> Self {
        GenericLicenseParser {
            license_db,
            strategy,
            _phantom: std::marker::PhantomData,
        }
    }

    /// Create a new parser with a specific strategy and database provider
    pub fn new<P: LicenseDatabaseProvider<T>>(strategy: S, provider: P) -> Result<Self, P::Error> {
        let license_db = provider.load_licenses()?;
        
        Ok(GenericLicenseParser {
            license_db,
            strategy,
            _phantom: std::marker::PhantomData,
        })
    }

    /// Parse a license expression into an SPDX expression tree
    pub fn parse(&self, expression: &str) -> Result<SpdxExpr, String> {
        let tokens = self.tokenize(expression)?;
        self.parse_or_expression(&tokens, &mut 0)
    }

    /// Analyze a license expression and return comprehensive analysis
    pub fn analyze(&self, expression: &str) -> LicenseAnalysis<T> {
        let parsed = match self.parse(expression) {
            Ok(expr) => Some(expr),
            Err(err) => {
                log::error!("Failed to parse license expression: {}", err);
                None
            },
        };

        let possible_licenses = if let Some(ref expr) = parsed {
            self.evaluate_expression(expr)
        } else {
            Vec::new()
        };

        let strongest_copyleft = self.strategy.find_strongest_copyleft(&possible_licenses);
        let recommended_choice = self.strategy.choose_recommended_license(&possible_licenses);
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

    fn evaluate_expression(&self, expr: &SpdxExpr) -> Vec<GenericLicense<T>> {
        match expr {
            SpdxExpr::License(id) => {
                let lowercase_id = id.to_lowercase();
                if let Some(license) = self.license_db.get(&lowercase_id) {
                    vec![license.clone()]
                } else {
                    // Handle unknown licenses - create a placeholder with unknown strength
                    // This requires the copyleft strength type to have a way to create unknown variants
                    // For now, return empty vec to indicate unknown license
                    log::warn!("Unknown license encountered: {}", id);
                    Vec::new()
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
                // In a full implementation, you'd handle specific exceptions
                self.evaluate_expression(license_expr)
            }
        }
    }

    fn find_compatible_licenses(&self, left: &[GenericLicense<T>], right: &[GenericLicense<T>]) -> Vec<GenericLicense<T>> {
        let mut compatible = Vec::new();

        for left_lic in left {
            for right_lic in right {
                if self.strategy.are_licenses_compatible(left_lic, right_lic) {
                    let stronger = self.strategy.choose_stronger_license(left_lic, right_lic);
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
                    let stronger = self.strategy.choose_stronger_license(left_lic, right_lic);
                    if !compatible.iter().any(|l: &GenericLicense<T>| l.id == stronger.id) {
                        compatible.push(stronger);
                    }
                }
            }
        }

        compatible
    }

    fn assess_risk_level(&self, strongest: &Option<T>, licenses: &[GenericLicense<T>]) -> RiskLevel {
        if licenses.is_empty() {
            return RiskLevel::Critical;
        }

        match strongest {
            Some(strength) => {
                match strength.risk_order() {
                    0..=3 => RiskLevel::Low,
                    4..=6 => RiskLevel::Medium,
                    7..=9 => RiskLevel::High,
                    10..=11 => RiskLevel::Critical,
                    _ => RiskLevel::Unknown,
                }
            }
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

            // Add risk-based compliance notes
            match rec.copyleft_strength.risk_order() {
                0..=2 => {
                    notes.push("Low risk: Minimal compliance requirements".to_string());
                    notes.push("Required: Include license notice and attribution".to_string());
                }
                3..=6 => {
                    notes.push("Medium risk: Moderate compliance requirements".to_string());
                    notes.push("Review: Check specific license terms and conditions".to_string());
                }
                7..=9 => {
                    notes.push("High risk: Significant compliance requirements".to_string());
                    notes.push("Required: Provide source code for derivative works".to_string());
                    notes.push("Caution: May affect entire codebase licensing".to_string());
                }
                10..=11 => {
                    notes.push("Critical risk: Severe compliance requirements or unknown terms".to_string());
                    notes.push("Required: Legal review before use".to_string());
                }
                _ => {
                    notes.push("Unknown risk level: Manual review required".to_string());
                }
            }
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
            return conflicts;
        }

        // Check for high-risk combinations
        let high_risk_count = licenses.iter()
            .filter(|l| l.copyleft_strength.risk_order() >= 7)
            .count();

        if high_risk_count > 1 {
            conflicts.push("Multiple high-risk licenses detected - potential compatibility issues".to_string());
        }

        // Check for specific known conflicts
        let has_gpl2_only = licenses.iter().any(|l| l.id == "GPL-2.0-only");
        let has_gpl3 = licenses.iter().any(|l| l.id.contains("GPL-3.0"));

        if has_gpl2_only && has_gpl3 {
            conflicts.push("GPL-2.0-only is incompatible with GPL-3.0+ licenses".to_string());
        }

        conflicts
    }

    /// Get the underlying license database
    pub fn get_license_database(&self) -> &HashMap<String, GenericLicense<T>> {
        &self.license_db
    }

    /// Update the license database
    pub fn update_license_database(&mut self, new_db: HashMap<String, GenericLicense<T>>) {
        self.license_db = new_db;
    }

    /// Get a reference to the strategy
    pub fn get_strategy(&self) -> &S {
        &self.strategy
    }
}