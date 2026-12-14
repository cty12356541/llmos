//! Private, offline library for one OS account and the pinned survey worker.
//! The embedding host authenticates the account and supplies its private root,
//! the installation and a revocable session grant. Artifact discovery itself
//! confers no authority. Neither a path nor an identity comes from a request.
//! Only the report Artifact head selects the current version. Commands are
//! immutable audit records and recoverable edits, never work to auto-retry.
mod guard;
mod model;
mod store;
mod witness;

use std::path::Path;

use crate::{Execution, Grant, Result, Runner, Verb};
use model::{Document, INPUT_LIMIT, INVALID, Patch, Report, WORKER, encode, verify_execution};
use serde::Deserialize;
use serde_json::{Value, json};
use store::{Command, Library};

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Html,
    Json,
}

#[derive(Deserialize)]
#[serde(
    tag = "op",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Request {
    List {
        after: Option<String>,
    },
    Create {
        command_id: String,
        report_json: String,
    },
    Open {
        report_id: String,
    },
    Edit {
        command_id: String,
        report_id: String,
        expected_revision: u64,
        expected_sha256: String,
        route: String,
        checkpoint: String,
        status: String,
        note: String,
    },
    Query {
        command_id: String,
    },
    Dismiss {
        command_id: String,
    },
    Search {
        report_id: String,
        expected_revision: u64,
        expected_sha256: String,
        query: String,
    },
    Export {
        report_id: String,
        expected_revision: u64,
        expected_sha256: String,
        format: Format,
    },
}

#[derive(Debug)]
pub struct Outcome {
    pub response: Value,
    pub export: Option<Vec<u8>>,
}

impl Outcome {
    fn json(response: Value) -> Self {
        Self {
            response,
            export: None,
        }
    }
}

struct Session<'a, R, G> {
    runner: &'a R,
    grant: &'a G,
    library: Library,
}

impl<R: Runner, G: Grant> Session<'_, R, G> {
    fn execute(&self, verb: Verb, input: &[u8]) -> Result<(Vec<u8>, Execution)> {
        if input.len() > INPUT_LIMIT {
            return Err(INVALID);
        }
        self.grant.check()?;
        self.runner.recheck()?;
        self.grant.check()?;
        let (output, execution) = self.runner.run(verb, input)?;
        self.grant.check()?;
        self.runner.recheck()?;
        verify_execution(verb, input, &output, &execution)?;
        Ok((output, execution))
    }

    fn publish<T>(&self, f: impl FnOnce() -> Result<T>) -> Result<T> {
        self.runner.recheck()?;
        self.grant.publish(f)
    }

    fn submit(
        &self,
        command_id: String,
        verb: Verb,
        input: &[u8],
        expected: Report,
        slot: u64,
        edit: Option<Patch>,
    ) -> Result<Value> {
        let (output, execution) = self.execute(verb, input)?;
        let doc = Document::parse(&output).map_err(|_| WORKER)?;
        if doc.report != expected {
            return Err(WORKER);
        }
        let (record_count, issue_count) = doc.report.counts();
        let cmd = Command {
            command_id,
            report_id: doc.report.report_id,
            revision: doc.report.revision,
            sha256: doc.report_sha256,
            artifact_revision: slot,
            edit,
            execution,
            identity: self.runner.identity().clone(),
            record_count,
            issue_count,
        };
        // Acquire the directory lock before either grant publication, never
        // while holding the grant. The worker and its validation run outside.
        self.library.serialized(self.grant, || {
            self.publish(|| self.library.reserve(&cmd, &output))?;
            self.publish(|| self.library.commit(&cmd, &output))?;
            self.grant.check()?;
            self.library.query(&cmd.command_id, false)
        })
    }

    fn edit(&self, command_id: String, report_id: &str, patch: Patch) -> Result<Value> {
        self.library.unused(&command_id)?;
        let head = self.library.head(report_id)?;
        let (current, _) = self.library.read(report_id, head)?;
        // Imported business revisions need not start at 1. Each edit advances
        // both counters by one. Resolve the exact immutable base even if stale.
        let offset = current
            .report
            .revision
            .checked_sub(patch.expected_revision)
            .ok_or("stale")?;
        let slot = head.checked_sub(offset).filter(|s| *s > 0).ok_or("stale")?;
        let base = if head == slot {
            current
        } else {
            self.library.read(report_id, slot)?.0
        };
        let input = base.edit_input(&patch)?;
        let expected = base.report.edited(&patch)?;
        self.submit(
            command_id,
            Verb::Edit,
            &input,
            expected,
            slot + 1,
            Some(patch),
        )
    }

    fn current(
        &self,
        report_id: &str,
        verb: Verb,
        base: Option<(u64, String)>,
        query: Option<&str>,
    ) -> Result<Outcome> {
        let head = self.library.head(report_id)?;
        let (doc, receipt) = self.library.read(report_id, head)?;
        if let Some((revision, sha256)) = &base {
            doc.check_base(*revision, sha256)?;
        }
        let input = match query {
            Some(q) => doc.search_input(q)?,
            None => encode(&doc)?,
        };
        let (output, _) = self.execute(verb, &input)?;
        let result = match verb {
            Verb::Search => Outcome::json(doc.search_result(query.ok_or(INVALID)?, &output)?),
            Verb::Open => {
                let opened = Document::parse(&output).map_err(|_| WORKER)?;
                if opened.report != doc.report {
                    return Err(WORKER);
                }
                if base.is_some() {
                    Outcome {
                        response: json!({}),
                        export: Some(output),
                    }
                } else {
                    let (history, incomplete) = self.library.history(report_id, head)?;
                    let mut result = json!({"document":opened,"receipt":receipt,"history":history});
                    if incomplete {
                        result["historyIncomplete"] = json!(true);
                    }
                    Outcome::json(result)
                }
            }
            Verb::Export => {
                doc.check_html(&output)?;
                Outcome {
                    response: json!({}),
                    export: Some(output),
                }
            }
            _ => return Err(INVALID),
        };
        if self.library.head(report_id)? != head {
            return Err("stale");
        }
        Ok(result)
    }

    fn handle(&self, request: Request) -> Result<Outcome> {
        let response = match request {
            Request::List { after } => self.library.list(self.grant, after.as_deref())?,
            Request::Create {
                command_id,
                report_json,
            } => {
                self.library.unused(&command_id)?;
                let input = report_json.as_bytes();
                let (verb, report) = Report::import(input)?;
                self.submit(command_id, verb, input, report, 1, None)?
            }
            Request::Edit {
                command_id,
                report_id,
                expected_revision,
                expected_sha256,
                route,
                checkpoint,
                status,
                note,
            } => self.edit(
                command_id,
                &report_id,
                Patch {
                    expected_revision,
                    expected_sha256,
                    route,
                    checkpoint,
                    status,
                    note,
                },
            )?,
            Request::Query { command_id } => self.library.serialized(self.grant, || {
                self.grant.check()?;
                self.library.query(&command_id, true)
            })?,
            Request::Dismiss { command_id } => {
                self.library.serialized(self.grant, || {
                    self.publish(|| self.library.dismiss(&command_id))
                })?;
                json!({"dismissed":true})
            }
            Request::Open { report_id } => return self.current(&report_id, Verb::Open, None, None),
            Request::Search {
                report_id,
                expected_revision,
                expected_sha256,
                query,
            } => {
                return self.current(
                    &report_id,
                    Verb::Search,
                    Some((expected_revision, expected_sha256)),
                    Some(&query),
                );
            }
            Request::Export {
                report_id,
                expected_revision,
                expected_sha256,
                format,
            } => {
                let verb = match format {
                    Format::Html => Verb::Export,
                    Format::Json => Verb::Open,
                };
                return self.current(
                    &report_id,
                    verb,
                    Some((expected_revision, expected_sha256)),
                    None,
                );
            }
        };
        Ok(Outcome::json(response))
    }
}

/// Initialize a private, unpublished report directory inside the host's
/// grant publication. No caller identity, command or business data is added.
/// This schema lock is local to a brand new directory, never a live library.
///
/// # Errors
///
/// Reject any existing or incomplete library. Only a pristine directory can
/// be initialized before the account records the database's file identity.
pub fn initialize_empty(root: &Path) -> Result<()> {
    let _lock = guard::lock(root)?;
    if guard::inspect(root)?.is_some() {
        return Err("storage");
    }
    let store = nlos_artifact::ArtifactStore::open(root).map_err(|_| "storage")?;
    drop(store);
    guard::confirm(root, None)?;
    witness::initialize(root)
}

/// Resolve and run one authorized operation. The host must publish any returned
/// export bytes under the same live grant before exposing the resulting file.
///
/// # Errors
///
/// Returns a stable refusal code without document content or filesystem paths.
pub fn dispatch(
    root: &Path,
    runner: &impl Runner,
    grant: &impl Grant,
    request: Request,
) -> Result<Outcome> {
    grant.check()?;
    runner.recheck()?;
    grant.check()?;
    let library = Library::open(root, runner.identity(), grant)?;
    // Another first opener can hold the schema lock longer than the grant.
    grant.check()?;
    let result = Session {
        runner,
        grant,
        library,
    }
    .handle(request);
    grant.check()?;
    runner.recheck()?;
    grant.check()?;
    result.map_err(|error| match error {
        store::BAD_ENTRY => "storage",
        other => other,
    })
}
