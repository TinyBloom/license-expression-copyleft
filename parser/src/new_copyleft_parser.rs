use std::collections::HashMap;
use crate::models::{NewCopyleftStrength, GenericLicense, SpdxExpr, LicenseAnalysis, CopyleftStrength};
use crate::copyleft_strategy::CopyleftAnalysisStrategy;
use crate::generic_license_parser::GenericLicenseParser;

/// Specialized parser for NewCopyleftStrength that can handle unknown licenses
pub struct NewCopyleftParser<S: CopyleftAnalysisStrategy<NewCopyleftStrength>> {
    inner_parser: GenericLicenseParser<NewCopyleftStrength, S>,
}

impl<S: CopyleftAnalysisStrategy<NewCopyleftStrength>> NewCopyleftParser<S> {
    /// Create a new parser with a specific strategy
    pub fn new(strategy: S, license_db: HashMap<String, GenericLicense<NewCopyleftStrength>>) -> Self {
        NewCopyleftParser {
            inner_parser: GenericLicenseParser::with_database(strategy, license_db),
        }
    }

    /// Parse a license expression
    pub fn parse(&self, expression: &str) -> Result<SpdxExpr, String> {
        self.inner_parser.parse(expression)
    }

    /// Analyze a license expression with enhanced unknown license handling
    pub fn analyze(&self, expression: &str) -> LicenseAnalysis<NewCopyleftStrength> {
        let parsed = match self.parse(expression) {
            Ok(expr) => Some(expr),
            Err(err) => {
                log::error!("Failed to parse license expression: {}", err);
                None
            },
        };

        let possible_licenses = if let Some(ref expr) = parsed {
            self.evaluate_expression_with_unknown_handling(expr)
        } else {
            Vec::new()
        };

        let strongest_copyleft = self.inner_parser.get_strategy().find_strongest_copyleft(&possible_licenses);
        let recommended_choice = self.inner_parser.get_strategy().choose_recommended_license(&possible_licenses);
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

    /// Enhanced expression evaluation that creates unknown license entries
    fn evaluate_expression_with_unknown_handling(&self, expr: &SpdxExpr) -> Vec<GenericLicense<NewCopyleftStrength>> {
        match expr {
            SpdxExpr::License(id) => {
                let lowercase_id = id.to_lowercase();
                if let Some(license) = self.inner_parser.get_license_database().get(&lowercase_id) {
                    vec![license.clone()]
                } else {
                    // Create unknown license entry
                    vec![GenericLicense {
                        id: id.clone(),
                        name: format!("Unknown License: {}", id),
                        copyleft_strength: NewCopyleftStrength::UnstatedLicense,
                    }]
                }
            }
            SpdxExpr::Or(left, right) => {
                let mut result = self.evaluate_expression_with_unknown_handling(left);
                result.extend(self.evaluate_expression_with_unknown_handling(right));
                result
            }
            SpdxExpr::And(left, right) => {
                let left_licenses = self.evaluate_expression_with_unknown_handling(left);
                let right_licenses = self.evaluate_expression_with_unknown_handling(right);
                self.find_compatible_licenses(&left_licenses, &right_licenses)
            }
            SpdxExpr::With(license_expr, _exception) => {
                // For now, treat WITH expressions as the base license
                self.evaluate_expression_with_unknown_handling(license_expr)
            }
        }
    }

    fn find_compatible_licenses(&self, left: &[GenericLicense<NewCopyleftStrength>], right: &[GenericLicense<NewCopyleftStrength>]) -> Vec<GenericLicense<NewCopyleftStrength>> {
        let mut compatible = Vec::new();

        for left_lic in left {
            for right_lic in right {
                if self.inner_parser.get_strategy().are_licenses_compatible(left_lic, right_lic) {
                    let stronger = self.inner_parser.get_strategy().choose_stronger_license(left_lic, right_lic);
                    if !compatible.iter().any(|l: &GenericLicense<NewCopyleftStrength>| l.id == stronger.id) {
                        compatible.push(stronger);
                    }
                }
            }
        }

        // If no compatible licenses found, return the stronger of all combinations
        if compatible.is_empty() {
            for left_lic in left {
                for right_lic in right {
                    let stronger = self.inner_parser.get_strategy().choose_stronger_license(left_lic, right_lic);
                    if !compatible.iter().any(|l: &GenericLicense<NewCopyleftStrength>| l.id == stronger.id) {
                        compatible.push(stronger);
                    }
                }
            }
        }

        compatible
    }

    fn assess_risk_level(&self, strongest: &Option<NewCopyleftStrength>, licenses: &[GenericLicense<NewCopyleftStrength>]) -> crate::models::RiskLevel {
        if licenses.is_empty() {
            return crate::models::RiskLevel::Critical;
        }

        match strongest {
            Some(strength) => {
                match strength.risk_order() {
                    0..=3 => crate::models::RiskLevel::Low,
                    4..=6 => crate::models::RiskLevel::Medium,
                    7..=9 => crate::models::RiskLevel::High,
                    10..=11 => crate::models::RiskLevel::Critical,
                    _ => crate::models::RiskLevel::Unknown,
                }
            }
            None => crate::models::RiskLevel::Unknown,
        }
    }

    fn generate_compliance_notes(&self, licenses: &[GenericLicense<NewCopyleftStrength>], recommended: &Option<GenericLicense<NewCopyleftStrength>>) -> Vec<String> {
        let mut notes = Vec::new();

        if licenses.is_empty() {
            notes.push("No compatible licenses found - this is a licensing conflict!".to_string());
            return notes;
        }

        if let Some(rec) = recommended {
            notes.push(format!("Recommended license choice: {}", rec.id));
            notes.push(format!("License type: {}", rec.copyleft_strength.description()));

            // Add specific compliance notes based on NewCopyleftStrength
            match rec.copyleft_strength {
                NewCopyleftStrength::Copyleft => {
                    notes.push("Copyleft: All derivative works must use compatible licenses".to_string());
                    notes.push("Required: Provide complete source code upon distribution".to_string());
                    notes.push("Caution: Static linking may affect entire codebase".to_string());
                }
                NewCopyleftStrength::CopyleftLimited => {
                    notes.push("Limited Copyleft: Only modifications to this component must be open-sourced".to_string());
                    notes.push("Dynamic linking generally acceptable".to_string());
                }
                NewCopyleftStrength::Permissive | NewCopyleftStrength::PublicDomain => {
                    notes.push("Permissive/Public Domain: Minimal compliance requirements".to_string());
                    notes.push("Required: Include license notice and attribution".to_string());
                }
                NewCopyleftStrength::CLA => {
                    notes.push("CLA: Contributor License Agreement required for contributions".to_string());
                    notes.push("Review: Ensure all contributors have signed appropriate CLA".to_string());
                }
                NewCopyleftStrength::Commercial => {
                    notes.push("Commercial: Proprietary license with commercial terms".to_string());
                    notes.push("Review: Check license terms for usage restrictions and fees".to_string());
                    notes.push("Caution: May have redistribution limitations".to_string());
                }
                NewCopyleftStrength::FreeRestricted => {
                    notes.push("Free Restricted: Permissive-style license with usage restrictions".to_string());
                    notes.push("Review: Check specific restrictions on usage or redistribution".to_string());
                }
                NewCopyleftStrength::PatentLicense => {
                    notes.push("Patent License: Covers patent rights rather than software copyright".to_string());
                    notes.push("Review: Ensure patent license terms are compatible with software usage".to_string());
                }
                NewCopyleftStrength::ProprietaryFree => {
                    notes.push("Proprietary Free: Free to use but with proprietary terms".to_string());
                    notes.push("Review: Check specific terms and conditions for usage".to_string());
                }
                NewCopyleftStrength::SourceAvailable => {
                    notes.push("Source Available: Source code provided without full open-source compliance".to_string());
                    notes.push("Review: Check redistribution and modification rights".to_string());
                }
                NewCopyleftStrength::UnstatedLicense => {
                    notes.push("Unknown license: Manual legal review required".to_string());
                    notes.push("Critical: Cannot determine compliance requirements".to_string());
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

    fn find_conflicts(&self, licenses: &[GenericLicense<NewCopyleftStrength>]) -> Vec<String> {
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

        // Check for unknown licenses
        let unknown_count = licenses.iter()
            .filter(|l| matches!(l.copyleft_strength, NewCopyleftStrength::UnstatedLicense))
            .count();

        if unknown_count > 0 {
            conflicts.push(format!("{} unknown license(s) detected - legal review required", unknown_count));
        }

        // Check for specific known conflicts
        let has_gpl2_only = licenses.iter().any(|l| l.id == "GPL-2.0-only");
        let has_gpl3 = licenses.iter().any(|l| l.id.contains("GPL-3.0"));

        if has_gpl2_only && has_gpl3 {
            conflicts.push("GPL-2.0-only is incompatible with GPL-3.0+ licenses".to_string());
        }

        conflicts
    }

    /// Get access to the underlying generic parser
    pub fn get_inner_parser(&self) -> &GenericLicenseParser<NewCopyleftStrength, S> {
        &self.inner_parser
    }
}