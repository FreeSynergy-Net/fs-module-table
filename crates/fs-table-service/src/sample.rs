//! The sample data of the module: kinds and records shipped as data.
//!
//! Pattern: Builder (from data) - `catalog/sample.toml` (the import format, TOML) read at the edge into the kinds and the drafts of
//! records; the records go in through the port like any other write, so the description checks every sample value too.

use std::collections::BTreeMap;
use std::fmt;

use fs_kernel_types::{CheckedName as _, KindName, TypeProblem, Utc};
use fs_table_module::{
    FieldName, KindProblem, RawField, RawKind, RawValue, RecordDraft, RecordKind, RecordPort,
    StoreProblem,
};
use serde::Deserialize;

use crate::catalog::SAMPLE;
use crate::kinds::KindSet;

#[derive(Deserialize)]
struct SampleField {
    name: String,
    basic: String,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    choices: Vec<String>,
    dimension: Option<String>,
}

#[derive(Deserialize)]
struct SampleKind {
    name: String,
    #[serde(default)]
    extends: Vec<String>,
    fields: Vec<SampleField>,
}

#[derive(Deserialize)]
struct SampleRecord {
    kind: String,
    values: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct File {
    kinds: Vec<SampleKind>,
    records: Vec<SampleRecord>,
}

/// Why the sample data did not load.
#[derive(Debug)]
#[non_exhaustive]
pub enum SampleProblem {
    /// The file is not the shape of the sample format.
    Format(String),
    /// A kind of the file is not accepted.
    Kind(KindProblem),
    /// A record names a field or a kind that is no name.
    Name(TypeProblem),
    /// A record names a kind the file does not define.
    UnknownKind(String),
    /// The store did not take a record.
    Store(StoreProblem),
}

impl fmt::Display for SampleProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format(why) => write!(f, "sample data: {why}"),
            Self::Kind(why) => write!(f, "sample kind: {why}"),
            Self::Name(why) => write!(f, "sample name: {}", why.code()),
            Self::UnknownKind(name) => write!(f, "sample record of unknown kind {name}"),
            Self::Store(why) => write!(f, "sample record: {why}"),
        }
    }
}

impl std::error::Error for SampleProblem {}

/// The sample kinds and the drafts of their records.
pub struct Sample {
    kinds: KindSet,
    records: Vec<(KindName, RecordDraft)>,
}

impl Sample {
    /// The sample shipped in `catalog/sample.toml`.
    ///
    /// # Errors
    /// [`SampleProblem`] for a file that does not read or holds a kind or a name that is not accepted.
    pub fn standard() -> Result<Self, SampleProblem> {
        Self::read(SAMPLE)
    }

    /// The sample in `text` (the import format of the module).
    ///
    /// # Errors
    /// [`SampleProblem`].
    pub fn read(text: &str) -> Result<Self, SampleProblem> {
        let file: File = toml::from_str(text).map_err(|e| SampleProblem::Format(e.to_string()))?;
        let mut kinds = KindSet::new();
        for k in file.kinds {
            let raw = RawKind {
                name: k.name,
                extends: k.extends,
                fields: k
                    .fields
                    .into_iter()
                    .map(|f| RawField {
                        name: f.name,
                        basic: f.basic,
                        required: f.required,
                        choices: f.choices,
                        dimension: f.dimension,
                    })
                    .collect(),
            };
            kinds = kinds.with(RecordKind::parse(&raw).map_err(SampleProblem::Kind)?);
        }
        let mut records = Vec::new();
        for r in file.records {
            let name = KindName::parse(&r.kind).map_err(SampleProblem::Name)?;
            kinds
                .resolve(&r.kind)
                .map_err(|_| SampleProblem::UnknownKind(r.kind.clone()))?;
            let mut draft = RecordDraft::new();
            for (field, value) in &r.values {
                draft = draft.with(
                    FieldName::parse(field).map_err(SampleProblem::Name)?,
                    RawValue::typed(value),
                );
            }
            records.push((name, draft));
        }
        Ok(Self { kinds, records })
    }

    /// The kinds of the sample.
    #[must_use]
    pub fn kinds(&self) -> &KindSet {
        &self.kinds
    }

    /// How many records the sample holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Whether the sample holds no record.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Puts the records into `port`, in the order of the file, as written at `at`.
    ///
    /// # Errors
    /// [`SampleProblem::Store`] for a record the description does not admit (nothing after it is stored).
    pub async fn seed<P: RecordPort>(&self, port: &P, at: Utc) -> Result<(), SampleProblem> {
        for (name, draft) in &self.records {
            let kind = self
                .kinds
                .resolve(name.as_str())
                .map_err(|_| SampleProblem::UnknownKind(name.to_string()))?;
            port.add(kind, draft.clone(), at)
                .await
                .map_err(SampleProblem::Store)?;
        }
        Ok(())
    }
}
