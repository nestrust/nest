//! Source: nestjs-upstream/packages/core/inspector/interfaces/extras.interface.ts.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Extras {
    pub orphaned_enhancers: Vec<OrphanedEnhancerDefinition>,
    pub attached_enhancers: Vec<AttachedEnhancerDefinition>,
}

impl Extras {
    pub(crate) fn to_json_string(&self) -> String {
        let orphaned = self
            .orphaned_enhancers
            .iter()
            .map(OrphanedEnhancerDefinition::to_json_string)
            .collect::<Vec<_>>()
            .join(",");
        let attached = self
            .attached_enhancers
            .iter()
            .map(AttachedEnhancerDefinition::to_json_string)
            .collect::<Vec<_>>()
            .join(",");
        format!("{{\"orphanedEnhancers\":[{orphaned}],\"attachedEnhancers\":[{attached}]}}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachedEnhancerDefinition {
    pub node_id: String,
}

impl AttachedEnhancerDefinition {
    fn to_json_string(&self) -> String {
        format!("{{\"nodeId\":{}}}", json_string(&self.node_id))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrphanedEnhancerDefinition {
    pub subtype: EnhancerSubtype,
    pub ref_label: String,
}

impl OrphanedEnhancerDefinition {
    fn to_json_string(&self) -> String {
        format!(
            "{{\"subtype\":{},\"ref\":{}}}",
            json_string(self.subtype.as_str()),
            json_string(&self.ref_label)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnhancerDefinition {
    ById {
        id: String,
        subtype: EnhancerSubtype,
    },
    ByName {
        name: String,
        method_key: Option<String>,
        subtype: EnhancerSubtype,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnhancerSubtype {
    Guard,
    Interceptor,
    Pipe,
    Filter,
}

impl EnhancerSubtype {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Guard => "guard",
            Self::Interceptor => "interceptor",
            Self::Pipe => "pipe",
            Self::Filter => "filter",
        }
    }
}

fn json_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len() + 2);
    escaped.push('"');
    for ch in value.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            ch if ch.is_control() => escaped.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => escaped.push(ch),
        }
    }
    escaped.push('"');
    escaped
}
