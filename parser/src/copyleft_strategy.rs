use crate::models::{CopyleftStrength, GenericLicense};

/// Trait for defining copyleft analysis strategies
pub trait CopyleftAnalysisStrategy<T: CopyleftStrength> {
    /// Check if two licenses are compatible
    fn are_licenses_compatible(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> bool;
    
    /// Choose the stronger license between two licenses
    fn choose_stronger_license(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> GenericLicense<T>;
    
    /// Find the strongest copyleft strength from a list of licenses
    fn find_strongest_copyleft(&self, licenses: &[GenericLicense<T>]) -> Option<T>;
    
    /// Choose the recommended license from a list of compatible licenses
    fn choose_recommended_license(&self, licenses: &[GenericLicense<T>]) -> Option<GenericLicense<T>>;
    
    /// Check specific compatibility between two licenses (for edge cases)
    fn check_specific_compatibility(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> bool;
    
    /// Check if two licenses belong to the same family
    fn same_license_family(&self, id1: &str, id2: &str) -> bool;
}

/// Default implementation for NewCopyleftStrength analysis
#[derive(Debug)]
pub struct DefaultCopyleftStrategy;

impl<T: CopyleftStrength> CopyleftAnalysisStrategy<T> for DefaultCopyleftStrategy {
    fn are_licenses_compatible(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> bool {
        // Same license is always compatible
        if a.id == b.id {
            return true;
        }

        // Get risk orders for comparison
        let a_risk = a.copyleft_strength.risk_order();
        let b_risk = b.copyleft_strength.risk_order();

        // Low risk licenses (1-3) are generally compatible with everything
        if a_risk <= 3 || b_risk <= 3 {
            return true;
        }

        // Medium risk licenses (4-6) have limited compatibility
        if a_risk <= 6 && b_risk <= 6 {
            return self.check_specific_compatibility(a, b);
        }

        // High risk licenses (7+) require specific checking
        self.check_specific_compatibility(a, b)
    }

    fn choose_stronger_license(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> GenericLicense<T> {
        let a_risk = a.copyleft_strength.risk_order();
        let b_risk = b.copyleft_strength.risk_order();

        if a_risk >= b_risk {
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

        // Prefer licenses with lower risk order (safer licenses)
        let mut sorted_licenses = licenses.to_vec();
        sorted_licenses.sort_by_key(|l| l.copyleft_strength.risk_order());

        sorted_licenses.into_iter().next()
    }

    fn check_specific_compatibility(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> bool {
        // Handle specific license compatibility based on actual SPDX identifiers
        match (a.id.as_str(), b.id.as_str()) {
            // GPL version compatibility
            ("GPL-2.0-only", id) if id.contains("GPL-3.0") => false,
            (id, "GPL-2.0-only") if id.contains("GPL-3.0") => false,
            ("GPL-2.0-or-later", id) if id.contains("GPL-3.0") => true,
            (id, "GPL-2.0-or-later") if id.contains("GPL-3.0") => true,

            // LGPL and GPL compatibility
            (id1, id2) if id1.contains("LGPL-3.0") && id2.contains("GPL-3.0") => true,
            (id1, id2) if id1.contains("GPL-3.0") && id2.contains("LGPL-3.0") => true,

            // Limited copyleft compatibility
            ("LGPL-2.1-only", "LGPL-2.1-or-later") => true,
            ("LGPL-2.1-or-later", "LGPL-2.1-only") => true,
            ("LGPL-3.0-only", "LGPL-3.0-or-later") => true,
            ("LGPL-3.0-or-later", "LGPL-3.0-only") => true,

            // Permissive and limited copyleft
            ("MIT", "LGPL-2.1") | ("LGPL-2.1", "MIT") => true,
            ("MIT", "LGPL-3.0") | ("LGPL-3.0", "MIT") => true,
            ("Apache-2.0", "LGPL-3.0") | ("LGPL-3.0", "Apache-2.0") => true,

            // Public Domain compatibility
            ("CC0-1.0", _) | (_, "CC0-1.0") => true,
            ("Unlicense", _) | (_, "Unlicense") => true,

            // Same license family
            (id1, id2) if CopyleftAnalysisStrategy::<T>::same_license_family(self, id1, id2) => true,

            // Default: conservative handling
            _ => {
                let a_risk = a.copyleft_strength.risk_order();
                let b_risk = b.copyleft_strength.risk_order();
                
                // If both are medium risk or lower, consider compatible
                a_risk <= 5 && b_risk <= 5
            }
        }
    }

    fn same_license_family(&self, id1: &str, id2: &str) -> bool {
        let families = [
            ("MIT", vec!["MIT", "Expat", "X11"]),
            ("BSD", vec!["BSD-2-Clause", "BSD-3-Clause", "BSD-4-Clause"]),
            ("Apache", vec!["Apache-1.1", "Apache-2.0"]),
            ("GPL", vec!["GPL-2.0", "GPL-3.0", "GPL-2.0-only", "GPL-3.0-only"]),
            ("LGPL", vec!["LGPL-2.0", "LGPL-2.1", "LGPL-3.0", "LGPL-2.1-only", "LGPL-3.0-only"]),
        ];

        for (_family, members) in families.iter() {
            let id1_in = members.iter().any(|m| id1.contains(m));
            let id2_in = members.iter().any(|m| id2.contains(m));
            if id1_in && id2_in {
                return true;
            }
        }
        false
    }
}

/// Strict copyleft analysis strategy - more conservative approach
#[derive(Debug)]
pub struct StrictCopyleftStrategy;

impl<T: CopyleftStrength> CopyleftAnalysisStrategy<T> for StrictCopyleftStrategy {
    fn are_licenses_compatible(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> bool {
        // Same license is always compatible
        if a.id == b.id {
            return true;
        }

        let a_risk = a.copyleft_strength.risk_order();
        let b_risk = b.copyleft_strength.risk_order();

        // Only very low risk licenses (1-2) are broadly compatible
        if a_risk <= 2 || b_risk <= 2 {
            return true;
        }

        // Everything else requires specific checking
        self.check_specific_compatibility(a, b)
    }

    fn choose_stronger_license(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> GenericLicense<T> {
        let a_risk = a.copyleft_strength.risk_order();
        let b_risk = b.copyleft_strength.risk_order();

        if a_risk >= b_risk {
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

        // In strict mode, prefer the safest (lowest risk) license
        let mut sorted_licenses = licenses.to_vec();
        sorted_licenses.sort_by_key(|l| l.copyleft_strength.risk_order());

        sorted_licenses.into_iter().next()
    }

    fn check_specific_compatibility(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> bool {
        // Strict mode: only allow very specific known compatible combinations
        match (a.id.as_str(), b.id.as_str()) {
            // Public Domain with anything
            ("CC0-1.0", _) | (_, "CC0-1.0") => true,
            ("Unlicense", _) | (_, "Unlicense") => true,
            
            // MIT with permissive licenses
            ("MIT", "BSD-2-Clause") | ("BSD-2-Clause", "MIT") => true,
            ("MIT", "BSD-3-Clause") | ("BSD-3-Clause", "MIT") => true,
            
            // Same license family with exact version compatibility
            (id1, id2) if CopyleftAnalysisStrategy::<T>::same_license_family(self, id1, id2) => true,
            
            // Default: incompatible
            _ => false,
        }
    }

    fn same_license_family(&self, id1: &str, id2: &str) -> bool {
        // Strict family matching - only exact matches within families
        let families = [
            vec!["MIT", "Expat"],
            vec!["BSD-2-Clause", "BSD-3-Clause"],
            vec!["Apache-1.1", "Apache-2.0"],
            vec!["GPL-2.0-only", "GPL-2.0-or-later"],
            vec!["GPL-3.0-only", "GPL-3.0-or-later"],
            vec!["LGPL-2.1-only", "LGPL-2.1-or-later"],
            vec!["LGPL-3.0-only", "LGPL-3.0-or-later"],
        ];

        for family in families.iter() {
            if family.contains(&id1) && family.contains(&id2) {
                return true;
            }
        }
        false
    }
}

/// Permissive copyleft analysis strategy - more lenient approach
#[derive(Debug)]
pub struct PermissiveCopyleftStrategy;

impl<T: CopyleftStrength> CopyleftAnalysisStrategy<T> for PermissiveCopyleftStrategy {
    fn are_licenses_compatible(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> bool {
        // Same license is always compatible
        if a.id == b.id {
            return true;
        }

        let a_risk = a.copyleft_strength.risk_order();
        let b_risk = b.copyleft_strength.risk_order();

        // Very permissive: allow compatibility up to medium-high risk
        if a_risk <= 7 || b_risk <= 7 {
            return true;
        }

        // Only reject the highest risk combinations
        self.check_specific_compatibility(a, b)
    }

    fn choose_stronger_license(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> GenericLicense<T> {
        let a_risk = a.copyleft_strength.risk_order();
        let b_risk = b.copyleft_strength.risk_order();

        if a_risk >= b_risk {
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

        // Permissive mode: prefer the most permissive license available
        let mut sorted_licenses = licenses.to_vec();
        sorted_licenses.sort_by_key(|l| l.copyleft_strength.risk_order());

        sorted_licenses.into_iter().next()
    }

    fn check_specific_compatibility(&self, a: &GenericLicense<T>, b: &GenericLicense<T>) -> bool {
        let a_risk = a.copyleft_strength.risk_order();
        let b_risk = b.copyleft_strength.risk_order();

        // Permissive mode: only reject the most problematic combinations
        match (a_risk, b_risk) {
            // Reject combinations involving unstated licenses
            (11, _) | (_, 11) => false,
            // Reject commercial + copyleft combinations
            (10, 8..=9) | (8..=9, 10) => false,
            // Allow everything else
            _ => true,
        }
    }

    fn same_license_family(&self, id1: &str, id2: &str) -> bool {
        // Permissive family matching - broader interpretation
        let families = [
            ("MIT", vec!["MIT", "Expat", "X11", "ISC"]),
            ("BSD", vec!["BSD-2-Clause", "BSD-3-Clause", "BSD-4-Clause", "0BSD"]),
            ("Apache", vec!["Apache-1.1", "Apache-2.0"]),
            ("GPL", vec!["GPL-2.0", "GPL-3.0", "GPL-2.0-only", "GPL-3.0-only", "GPL-2.0-or-later", "GPL-3.0-or-later"]),
            ("LGPL", vec!["LGPL-2.0", "LGPL-2.1", "LGPL-3.0", "LGPL-2.1-only", "LGPL-3.0-only", "LGPL-2.1-or-later", "LGPL-3.0-or-later"]),
            ("Creative Commons", vec!["CC0-1.0", "CC-BY-4.0", "CC-BY-SA-4.0"]),
        ];

        for (_family, members) in families.iter() {
            let id1_in = members.iter().any(|m| id1.contains(m));
            let id2_in = members.iter().any(|m| id2.contains(m));
            if id1_in && id2_in {
                return true;
            }
        }
        false
    }
}