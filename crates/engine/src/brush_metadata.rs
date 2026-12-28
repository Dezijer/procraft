// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Copyright (c) 2026 the Dezijer fork contributors.
//! Bounded, inert brush-archive metadata passed through between versions. The original object
//! table and arbitrary custom objects aren't retained; safe objects are rebuilt from data.

use std::sync::Arc;

use crate::keyed::{Archive, Builder, Object};
use crate::plist::Value;

const MAX_FIELDS: usize = 64;
const MAX_ROOT_FIELDS: usize = 1024;
const MAX_DEPTH: usize = 12;
const MAX_ELEMENTS: usize = 128;
const MAX_NODES: usize = 1024;
const MAX_BYTES: usize = 16 * 1024;
const MAX_TEXT: usize = 1024;
// The serialized copy contains class records, object offsets and base64 expansion as well as data.
const MAX_SAVED_TEXT: usize = 128 * 1024;

/// Unknown archive values we can reconstruct without retaining references, resources or classes
/// supplied by the original archive. Kept opaque to the renderer and studio.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OpaqueBrushFields(Arc<[(String, MetadataValue)]>);

#[derive(Clone, Debug, PartialEq)]
enum MetadataValue {
    Leaf(Value),
    Array(Vec<Self>),
    Dictionary(Vec<(String, Self)>),
    Reference(Box<Self>),
    NullReference,
    FoundationArray(bool, Vec<Self>),
    FoundationDictionary(bool, Vec<(Self, Self)>),
}

#[derive(Clone, Copy)]
struct Budget {
    nodes: usize,
    bytes: usize,
}

impl Budget {
    fn take(&mut self, bytes: usize) -> Option<()> {
        self.nodes = self.nodes.checked_sub(1)?;
        self.bytes = self.bytes.checked_sub(bytes)?;
        Some(())
    }
}

fn key_ok(key: &str) -> bool {
    !key.is_empty() && key.len() <= 128 && !key.starts_with('$') && !key.chars().any(char::is_control)
}

impl OpaqueBrushFields {
    pub(crate) fn capture(root: Object<'_>, owned: impl Fn(&str) -> bool) -> Self {
        let fields = root.fields();
        if fields.len() > MAX_ROOT_FIELDS {
            return Self::default();
        }
        let mut kept = Vec::new();
        let mut budget = Budget { nodes: MAX_NODES, bytes: MAX_BYTES };
        for (key, value) in fields {
            if kept.len() >= MAX_FIELDS {
                break;
            }
            if !key_ok(key) || owned(key) || fields.iter().filter(|(k, _)| k == key).count() != 1 {
                continue;
            }
            // Unsupported values do not consume the budget reserved for subsequent valid fields.
            let mut next = budget;
            if next.take(key.len() + 8).is_none() {
                continue;
            }
            if let Some(value) = MetadataValue::read(root, value, 0, &mut next) {
                kept.push((key.clone(), value));
                budget = next;
            }
        }
        Self(kept.into())
    }

    /// A copy small enough to keep directly in the brush library JSON. Revalidated when loaded;
    /// never a second copy of the source brush file or its images.
    pub fn saved_text(&self) -> Option<String> {
        if self.0.is_empty() {
            return None;
        }
        let mut builder = Builder::new();
        let mut fields = Vec::new();
        self.append(&mut builder, &mut fields, |_| false);
        let fields = fields.iter().map(|(key, v)| (key.as_str(), v.clone())).collect();
        let object = builder.object(&["NSObject"], fields);
        let text = crate::base64::encode(&builder.finish(object));
        (text.len() <= MAX_SAVED_TEXT).then_some(text)
    }

    /// A kept library may come from another version. Recheck bounds and the restricted value
    /// schema, excluding all controls now owned by the reader/writer.
    pub fn from_saved_text(text: &str) -> Self {
        if text.len() > MAX_SAVED_TEXT {
            return Self::default();
        }
        let Some(archive) = crate::base64::decode(text).and_then(|bytes| Archive::read(&bytes)) else {
            return Self::default();
        };
        archive.root().map_or_else(Self::default, |root| Self::capture(root, crate::brushfile::owned_archive_key))
    }

    /// Only append fields that the modern writer did not generate or reserve. In particular an
    /// optional old alias never overrides the modern values after they have been edited.
    pub(crate) fn append(
        &self,
        builder: &mut Builder,
        fields: &mut Vec<(String, Value)>,
        owned: impl Fn(&str) -> bool,
    ) {
        for (key, value) in self.0.iter() {
            if !owned(key) && !fields.iter().any(|(k, _)| k == key) {
                fields.push((key.clone(), value.write(builder)));
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

fn exact_fields(value: &Value, keys: &[&str]) -> bool {
    let Value::Dict(entries) = value else { return false };
    entries.len() == keys.len() && keys.iter().all(|key| entries.iter().filter(|(k, _)| k == key).count() == 1)
}

fn exact_class(root: Object<'_>, value: &Value, chain: &[&str]) -> bool {
    let Some(class) = value.get("$class").and_then(Value::as_uid).and_then(|id| root.referenced_value(id)) else {
        return false;
    };
    exact_fields(class, &["$classes", "$classname"])
        && class.get("$classname").and_then(Value::as_str) == chain.first().copied()
        && class.get("$classes").and_then(Value::as_array).is_some_and(|classes| {
            classes.len() == chain.len() && classes.iter().zip(chain).all(|(c, expected)| c.as_str() == Some(*expected))
        })
}

fn array_chain(mutable: bool) -> &'static [&'static str] {
    if mutable { &["NSMutableArray", "NSArray", "NSObject"] } else { &["NSArray", "NSObject"] }
}

fn dict_chain(mutable: bool) -> &'static [&'static str] {
    if mutable { &["NSMutableDictionary", "NSDictionary", "NSObject"] } else { &["NSDictionary", "NSObject"] }
}

impl MetadataValue {
    fn read(root: Object<'_>, value: &Value, depth: usize, budget: &mut Budget) -> Option<Self> {
        if depth > MAX_DEPTH {
            return None;
        }
        budget.take(8)?;
        let next = depth + 1;
        let list = |values: &[Value], budget: &mut Budget| -> Option<Vec<Self>> {
            if values.len() > MAX_ELEMENTS {
                return None;
            }
            values.iter().map(|value| Self::read(root, value, next, budget)).collect()
        };
        match value {
            Value::Null | Value::Bool(_) | Value::Int(_) => Some(Self::Leaf(value.clone())),
            Value::Real(v) | Value::Date(v) if v.is_finite() => Some(Self::Leaf(value.clone())),
            Value::String(s) if s.len() <= MAX_TEXT && !s.contains('\0') => {
                budget.take(s.len())?;
                Some(Self::Leaf(value.clone()))
            }
            Value::Array(values) => Some(Self::Array(list(values, budget)?)),
            Value::Dict(entries) => {
                if entries.len() > MAX_ELEMENTS {
                    return None;
                }
                let mut out = Vec::new();
                for (key, value) in entries {
                    if !key_ok(key) || out.iter().any(|(k, _)| k == key) {
                        return None;
                    }
                    budget.take(key.len())?;
                    out.push((key.clone(), Self::read(root, value, next, budget)?));
                }
                Some(Self::Dictionary(out))
            }
            Value::Uid(uid) => {
                let pointed = root.referenced_value(*uid)?;
                if pointed.as_str() == Some("$null") {
                    return Some(Self::NullReference);
                }
                if pointed.get("$class").is_some() {
                    // Accept only the normal Foundation collection records, of exactly their
                    // expected shape. No custom class, binary data or arbitrary object graph
                    // from the source is ever copied into the new archive.
                    for mutable in [false, true] {
                        if exact_fields(pointed, &["$class", "NS.objects"])
                            && exact_class(root, pointed, array_chain(mutable))
                        {
                            return Some(Self::FoundationArray(
                                mutable,
                                list(pointed.get("NS.objects")?.as_array()?, budget)?,
                            ));
                        }
                        if exact_fields(pointed, &["$class", "NS.keys", "NS.objects"])
                            && exact_class(root, pointed, dict_chain(mutable))
                        {
                            let keys = pointed.get("NS.keys")?.as_array()?;
                            let values = pointed.get("NS.objects")?.as_array()?;
                            if keys.len() != values.len() || keys.len() > MAX_ELEMENTS {
                                return None;
                            }
                            let mut pairs: Vec<(Self, Self)> = Vec::new();
                            for (k, v) in keys.iter().zip(values) {
                                let key = Self::read(root, k, next, budget)?;
                                let text = key.text()?;
                                if !key_ok(text) || pairs.iter().any(|(k, _)| k.text() == Some(text)) {
                                    return None;
                                }
                                pairs.push((key, Self::read(root, v, next, budget)?));
                            }
                            return Some(Self::FoundationDictionary(mutable, pairs));
                        }
                    }
                    return None;
                }
                // Only references to plain values. Reference chains and unsupported classes are
                // not carried through; bounded recursion also rejects cyclic collections.
                if matches!(pointed, Value::Uid(_) | Value::Data(_)) {
                    return None;
                }
                Some(Self::Reference(Box::new(Self::read(root, pointed, next, budget)?)))
            }
            _ => None, // opaque binary resources and non-finite numbers are deliberately excluded
        }
    }

    fn text(&self) -> Option<&str> {
        match self {
            Self::Leaf(Value::String(s)) => Some(s),
            Self::Reference(value) => value.text(),
            _ => None,
        }
    }

    fn write(&self, builder: &mut Builder) -> Value {
        match self {
            Self::Leaf(value) => value.clone(),
            Self::Array(values) => Value::Array(values.iter().map(|v| v.write(builder)).collect()),
            Self::Dictionary(entries) => {
                Value::Dict(entries.iter().map(|(k, v)| (k.clone(), v.write(builder))).collect())
            }
            Self::Reference(value) => {
                let value = value.write(builder);
                builder.add(value)
            }
            Self::NullReference => Builder::null(),
            Self::FoundationArray(mutable, values) => {
                let values = values.iter().map(|v| v.write(builder)).collect();
                builder.array(values, *mutable)
            }
            Self::FoundationDictionary(mutable, pairs) => {
                let keys = pairs.iter().map(|(k, _)| k.write(builder)).collect();
                let values = pairs.iter().map(|(_, v)| v.write(builder)).collect();
                builder.object(
                    dict_chain(*mutable),
                    vec![("NS.keys", Value::Array(keys)), ("NS.objects", Value::Array(values))],
                )
            }
        }
    }
}
