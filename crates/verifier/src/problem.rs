use anyhow::Result;
use inductir_protocol::{SCHEMA_VERSION, VerificationTask};
use inductir_seahorn::Export;
use sha2::{Digest, Sha256};

pub fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub struct Problem {
    source: String,
    pub(super) task: VerificationTask,
}

impl Problem {
    pub fn from_seahorn(id: &str, export: Export) -> Result<(Self, String)> {
        let mut problem = Self::parse(id, export.smtlib)?;
        problem.task.input_digest = digest(&export.original_bitcode);
        problem.task.entry_point = Some(export.entry_point);
        problem.task.frontend_command = export.frontend_command;
        problem.task.additional_frontend_commands = export.additional_frontend_commands;
        problem.task.export_command = export.export_command;
        Ok((problem, export.log))
    }

    pub fn parse(id: &str, source: String) -> Result<Self> {
        let chc_digest = digest(source.as_bytes());

        let mut task = VerificationTask {
            schema_version: SCHEMA_VERSION,
            task_id: id.into(),
            input_digest: chc_digest.clone(),
            chc_digest,
            property: String::new(),
            entry_point: None,
            export_command: Vec::new(),
            frontend_command: Vec::new(),
            additional_frontend_commands: Vec::new(),
            declarations: Default::default(),
            predicates: Default::default(),
            clauses: Vec::new(),
            query: String::new(),
            queries: Vec::new(),
        };

        inductir_z3::describe(&source, &mut task)?;
        Ok(Self { source, task })
    }

    pub fn task(&self) -> &VerificationTask {
        &self.task
    }

    pub fn source(&self) -> &str {
        &self.source
    }
}

impl AsRef<str> for Problem {
    fn as_ref(&self) -> &str {
        self.source()
    }
}
