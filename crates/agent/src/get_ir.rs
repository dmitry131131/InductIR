use crate::context_page::{Cursor, page, preview};
use inductir_seahorn::function_definitions;
use rig_agent::tool::{Tool, ToolContext};
use schemars::{JsonSchema, schema_for};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::convert::Infallible;

#[derive(Default, Deserialize, JsonSchema)]
pub(crate) struct IrRequest {
    /// Exact names as printed in the overview or LLVM IR, with an optional leading @.
    #[serde(default)]
    functions: Vec<String>,
    /// List available function names instead of reading their bodies.
    #[serde(default)]
    list: bool,
    #[serde(default)]
    cursor: Cursor,
}

pub(crate) struct GetIr {
    functions: BTreeMap<String, String>,
    entry: String,
}

impl GetIr {
    pub fn new(ir: &str, entry: Option<&str>) -> Option<Self> {
        let functions: BTreeMap<_, _> = function_definitions(ir)
            .map(|(name, body)| (name.to_owned(), body.to_owned()))
            .collect();

        let entry = entry
            .into_iter()
            .chain(["main"])
            .find_map(|name| functions.get_key_value(name))
            .or_else(|| functions.first_key_value())?
            .0
            .clone();

        Some(Self { functions, entry })
    }

    pub fn summary<'a>(&'a self, predicates: impl Iterator<Item = &'a str>) -> String {
        let mut seen = HashSet::from([self.entry.as_str()]);

        // SeaHorn commonly names block predicates function@block.
        let related = predicates.filter_map(|predicate| {
            let (function, _) = predicate.rsplit_once('@')?;
            self.functions
                .get_key_value(function)
                .map(|(name, _)| name.as_str())
        });

        let others = self
            .functions
            .keys()
            .map(String::as_str)
            .take_while(|_| self.functions.len() <= 8);
        let names = preview(
            std::iter::once(self.entry.as_str())
                .chain(related.chain(others).filter(|name| seen.insert(*name))),
        );

        format!(
            "LLVM: {} defined functions. Names: {names}.",
            self.functions.len()
        )
    }

    fn read(&self, request: IrRequest) -> String {
        if request.list {
            return page(self.functions.keys(), request.cursor);
        }

        let mut names = request.functions;

        if names.is_empty() {
            names.push(self.entry.clone());
        }

        let mut seen = HashSet::new();
        let mut bodies = Vec::new();

        for name in &names {
            let name = name.strip_prefix('@').unwrap_or(name);

            let Some(body) = self.functions.get(name) else {
                return format!(
                    "Unknown LLVM function {name:?}. Use get_ir with list=true for available names."
                );
            };

            if seen.insert(name) {
                bodies.push(body);
            }
        }

        page(bodies.into_iter(), request.cursor)
    }
}

impl Tool for GetIr {
    const NAME: &'static str = "get_ir";
    type Args = IrRequest;
    type Output = String;
    type Error = Infallible;

    fn description(&self) -> String {
        "Read LLVM definitions by function name. Batch related functions in one call. With no arguments read the default function shown first in the overview. Use list=true to browse names, or the returned cursor to continue the same selection.".into()
    }

    fn parameters(&self) -> serde_json::Value {
        schema_for!(IrRequest).into()
    }

    async fn call(&self, _: &mut ToolContext, request: IrRequest) -> Result<String, Infallible> {
        Ok(self.read(request))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_named_functions_with_quoted_symbols_in_a_single_batch() {
        let ir = "declare i32 @external()\ndefine %\"type@x\" @\"read value\"() {\n  unreachable\n}\n\ndefine i32 @helper() { ret i32 1 }\ndefine i32 @main() { ret i32 0 }\n";
        let tool = GetIr::new(ir, Some("helper")).unwrap();
        assert!(tool.read(IrRequest::default()).contains("ret i32 1"));

        let request = IrRequest {
            functions: vec!["@main".into(), "\"read value\"".into()],
            ..Default::default()
        };

        let result = tool.read(request);
        assert!(result.contains("ret i32 0"));
        assert!(result.contains("unreachable"));
        assert!(!result.contains("helper"));
        assert!(!result.contains("external"));
    }
}
