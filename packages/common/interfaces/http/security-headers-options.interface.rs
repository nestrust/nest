use crate::HttpValue;
use std::collections::BTreeMap;
pub type SecurityHeadersOptions = BTreeMap<String, HttpValue>;
pub type ContentSecurityPolicyOptions = BTreeMap<String, HttpValue>;
pub type ContentSecurityPolicyDirectiveValue = HttpValue;
pub type ReferrerPolicyToken = String;
