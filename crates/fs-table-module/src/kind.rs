//! The kind a person defines.
//!
//! Pattern: Interpreter of a kind description stored as data - the person's words are parsed at the edge (typed refusals, no panic)
//! into the same resolved `TypeDescription` that cut A emits at build time; the kind then TELLS whether a record or a value
//! is admitted (Tell, don't ask). Deviation from cut A: authored at run time, so parsed here instead of at build time.

use std::collections::{BTreeMap, BTreeSet};

use fs_kernel_types::{
    BaseKinds, BasicRules, BasicType, CheckedName as _, DimensionName, FieldDescription, KindName,
    KindSheet, PublishedKinds as _, RecordIssue, RecordProblem, TypeDescription, TypeRegistry,
};

use crate::label_word::label_word;
use crate::{FieldName, FieldValue, KindProblem, RawKind, RawValue, RecordDraft};

/// The program that owns the descriptions of person-defined kinds.
const OWNER_PROGRAM: &str = "fs-module-table";
/// The standard such a kind follows (its shape is the kind description of cut A).
const STANDARD: &str = "FreeSynergy kind description";

/// A kind a person defined: its name and its resolved description (the fields of `Object` and its own).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordKind {
    name: KindName,
    description: TypeDescription,
    columns: Vec<FieldName>,
}

impl RecordKind {
    /// Parses a kind as written.
    ///
    /// # Errors
    /// [`KindProblem`]: a bad or system name, an `extends` other than `Object`, no field, a bad or doubled field, an unknown
    /// basic type or a description the registry does not accept.
    pub fn parse(raw: &RawKind) -> Result<Self, KindProblem> {
        let name = KindName::parse(&raw.name).map_err(KindProblem::BadName)?;
        if BaseKinds.kind(&name).is_some() {
            return Err(KindProblem::SystemName(name));
        }
        if !raw
            .extends
            .iter()
            .all(|p| *p == KindName::object().as_str())
            || raw.extends.len() > 1
        {
            return Err(KindProblem::ExtendsOther);
        }
        if raw.fields.is_empty() {
            return Err(KindProblem::NoFields);
        }
        let mut own = TypeDescription::new(
            name.as_str(),
            OWNER_PROGRAM,
            STANDARD,
            &format!("kind.{}", label_word(name.as_str())),
        );
        let mut seen = BTreeSet::new();
        let mut columns = Vec::new();
        for (index, field) in raw.fields.iter().enumerate() {
            let field_name = FieldName::parse(&field.name)
                .map_err(|why| KindProblem::BadFieldName { index, why })?;
            if !seen.insert(field_name.clone()) {
                return Err(KindProblem::DuplicateField(field_name));
            }
            let basic = BasicType::from_word(&field.basic)
                .filter(|b| *b != BasicType::InlineText)
                .ok_or(KindProblem::UnknownBasicType { index })?;
            let mut d = FieldDescription::new(field_name.as_str(), basic)
                .label(&format!("field.{}", label_word(field_name.as_str())));
            d.required = field.required;
            d.choices.clone_from(&field.choices);
            if let Some(word) = &field.dimension {
                d.dimension = Some(
                    DimensionName::parse(word)
                        .map_err(|why| KindProblem::BadDimension { index, why })?,
                );
            }
            own = own.field(d);
            columns.push(field_name);
        }
        let sheet = KindSheet::new(own)
            .map_err(KindProblem::Description)?
            .extends(KindName::object());
        let mut registry = TypeRegistry::new();
        registry
            .resolve(vec![sheet], &BaseKinds)
            .map_err(KindProblem::Description)?;
        let description = registry
            .get(name.as_str())
            .cloned()
            .ok_or(KindProblem::NoFields)?;
        Ok(Self {
            name,
            description,
            columns,
        })
    }

    /// The name of the kind.
    #[must_use]
    pub fn name(&self) -> &KindName {
        &self.name
    }

    /// The fields the person declared, in the order written (the columns of the table; the fields every object has are not among them).
    #[must_use]
    pub fn columns(&self) -> &[FieldName] {
        &self.columns
    }

    /// The resolved description (what a table component shows its columns from).
    #[must_use]
    pub fn description(&self) -> &TypeDescription {
        &self.description
    }

    /// Whether `draft` is a whole record of this kind: each value is checked by the description.
    ///
    /// # Errors
    /// One [`RecordIssue`] per finding (unknown, read-only or missing field, a value that breaks its basic type, a unit of the wrong dimension).
    pub fn admit(
        &self,
        rules: &BasicRules,
        draft: &RecordDraft,
    ) -> Result<BTreeMap<FieldName, Vec<FieldValue>>, Vec<RecordIssue>> {
        let mut issues = Vec::new();
        let mut typed: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (field, values) in draft.values() {
            if self.is_read_only(field) {
                issues.push(RecordIssue::new(field.as_str(), 0, RecordProblem::ReadOnly));
            } else {
                typed.insert(
                    field.as_str().to_owned(),
                    values.iter().map(|v| v.as_str().to_owned()).collect(),
                );
            }
        }
        issues.extend(self.description.check_record(rules, &typed));
        if !issues.is_empty() {
            return Err(issues);
        }
        let mut admitted = BTreeMap::new();
        for (field, values) in draft.values() {
            let Some(description) = self.description.find_field(field.as_str()) else {
                continue;
            };
            let checked: Vec<FieldValue> = values
                .iter()
                .filter(|v| !v.as_str().trim().is_empty())
                .filter_map(|v| {
                    description
                        .check_typed(rules, v.as_str())
                        .ok()
                        .map(|c| FieldValue::admitted(description, c))
                })
                .collect();
            if !checked.is_empty() {
                admitted.insert(field.clone(), checked);
            }
        }
        Ok(admitted)
    }

    /// Whether `value` is a value of `field`: the canonical value, or none when an optional field is cleared.
    ///
    /// # Errors
    /// One [`RecordIssue`]: unknown or read-only field, a cleared required field, or the problem of the value.
    pub fn admit_field(
        &self,
        rules: &BasicRules,
        field: &FieldName,
        value: &RawValue,
    ) -> Result<Option<FieldValue>, RecordIssue> {
        let issue = |p| RecordIssue::new(field.as_str(), 0, p);
        let description = self
            .description
            .find_field(field.as_str())
            .ok_or_else(|| issue(RecordProblem::UnknownField))?;
        if description.read_only {
            return Err(issue(RecordProblem::ReadOnly));
        }
        if value.as_str().trim().is_empty() {
            return if description.required {
                Err(issue(RecordProblem::Missing))
            } else {
                Ok(None)
            };
        }
        self.description
            .check_value(rules, field.as_str(), value.as_str())
            .map(|canonical| Some(FieldValue::admitted(description, canonical)))
            .map_err(issue)
    }

    fn is_read_only(&self, field: &FieldName) -> bool {
        self.description
            .find_field(field.as_str())
            .is_some_and(|f| f.read_only)
    }
}
