use anyhow::{Result, ensure};
use regex::Regex;
use std::fmt::Write;
use std::sync::LazyLock;

// Match LLVM's own printer output after promoting stack slots. Only copy a closed
// integer computation into lli. Calls, memory, globals and inline assembly from
// outside this fragment must never acquire host semantics during confirmation.
const NAME: &str = r"[a-zA-Z0-9_$.\-]+";

static INSTRUCTION: LazyLock<Regex> = LazyLock::new(|| {
    let label = format!("%{NAME}");
    let value = format!(r"(?:{label}|-?[0-9]+|true|false)");
    let incoming = format!(r"\[ {value}, {label} \]");
    let ty = "(?:i1|i8|i16|i32|i64)";

    let expressions = [
        format!("(?:add|sub|mul|and|or|xor) {ty} {value}, {value}"),
        format!("icmp (?:eq|ne|[su](?:lt|le|gt|ge)) {ty} {value}, {value}"),
        format!("(?:zext|sext|trunc) {ty} {value} to {ty}"),
        format!("phi {ty} {incoming}(?:, {incoming})*"),
        r"call i32 @nd_int\(\)".into(),
    ]
    .join("|");

    let lines = [
        format!("{NAME}:"),
        format!("{label} = (?:{expressions})"),
        format!("br label {label}"),
        format!("br i1 {value}, label {label}, label {label}"),
        format!("ret i32 {value}"),
        r"call void @__VERIFIER_error\(\)".into(),
    ]
    .join("|");

    Regex::new(&format!("^(?:{lines})$")).unwrap()
});

static MAIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^define (?:dso_local )?i32 @main\(\)(?: (?:local_unnamed_addr|#[0-9]+))* \{$")
        .unwrap()
});

static LOOP_METADATA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r", !llvm\.loop ![0-9]+$").unwrap());

static CALL_ATTRIBUTES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r" #[0-9]+$").unwrap());

pub(super) enum Inputs {
    Repeated(i32),
    Witness(Vec<i32>),
}

impl Inputs {
    fn hook(&self) -> String {
        match self {
            Self::Repeated(value) => format!("define i32 @nd_int() {{ ret i32 {value} }}"),
            Self::Witness(values) if values.is_empty() => {
                "define i32 @nd_int() { call void @exit(i32 1) unreachable }".into()
            }
            Self::Witness(values) => {
                let count = values.len();

                let entries = values
                    .iter()
                    .map(|value| format!("i32 {value}"))
                    .collect::<Vec<_>>()
                    .join(", ");

                format!(
                    r#"
@inputs = private constant [{count} x i32] [{entries}]
@index = private global i32 0
define i32 @nd_int() {{
  %i = load i32, i32* @index
  %ok = icmp ult i32 %i, {count}
  br i1 %ok, label %read, label %missing
read:
  %ptr = getelementptr [{count} x i32], [{count} x i32]* @inputs, i32 0, i32 %i
  %value = load i32, i32* %ptr
  %next = add i32 %i, 1
  store i32 %next, i32* @index
  ret i32 %value
missing:
  call void @exit(i32 1)
  unreachable
}}"#
                )
            }
        }
    }
}

pub(super) fn scalar_module(ir: &str, inputs: &Inputs) -> Result<String> {
    let mut body = String::new();
    let mut in_main = false;
    let mut found_main = false;
    let mut declared_input = false;
    let mut declared_error = false;

    for line in ir.lines() {
        let line = line.split(';').next().unwrap_or("").trim();

        if line.is_empty() {
            continue;
        }

        if in_main {
            if line == "}" {
                in_main = false;
                continue;
            }

            let instruction = LOOP_METADATA.replace(line, "");

            let instruction = if instruction.contains("call ") {
                CALL_ATTRIBUTES.replace(&instruction, "")
            } else {
                instruction.as_ref().into()
            };

            ensure!(
                INSTRUCTION.is_match(&instruction),
                "Unsupported concrete instruction: {line}"
            );

            writeln!(body, "{instruction}")?;
            continue;
        }

        if MAIN.is_match(line) && !found_main {
            found_main = true;
            in_main = true;
        } else if let Some(decl) = line.strip_prefix("declare ") {
            let decl = CALL_ATTRIBUTES.replace(decl, "");
            let decl = decl.trim_end_matches(" local_unnamed_addr");

            match decl {
                "i32 @nd_int()" => declared_input = true,
                "void @__VERIFIER_error()" => declared_error = true,
                _ => {} // Other declarations are never copied or called.
            }
        } else {
            ensure!(
                line.starts_with("source_filename = ")
                    || line.starts_with("target ")
                    || line.starts_with("attributes #")
                    || line.starts_with('!'),
                "Unsupported concrete module item: {line}"
            );
        }
    }

    ensure!(
        found_main && !in_main && declared_error,
        "Expected main and the external __VERIFIER_error hook"
    );

    ensure!(
        !body.contains("@nd_int()") || declared_input,
        "Unsupported nd_int signature"
    );

    let hook = inputs.hook();

    Ok(format!(
        r#"
@message = private constant [15 x i8] c"inductir-error\00"
declare i32 @puts(i8*)
declare void @exit(i32)
{hook}
define void @__VERIFIER_error() {{
  call i32 @puts(i8* getelementptr ([15 x i8], [15 x i8]* @message, i32 0, i32 0))
  call void @exit(i32 0)
  unreachable
}}
define i32 @subject() {{
{body}
}}
define i32 @main() {{
  call i32 @subject()
  ret i32 0
}}
"#
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_effects_and_undefined_values_before_execution() {
        for instruction in [
            "call void @other()",
            "%v = call i32 asm \"\", \"=r\"()",
            "%v = add nsw i32 1, 2147483647",
            "%v = add i32 poison, 1",
        ] {
            let ir = format!(
                "declare void @__VERIFIER_error()\ndefine i32 @main() {{\n{instruction}\ncall void @__VERIFIER_error()\nret i32 0\n}}"
            );
            assert!(scalar_module(&ir, &Inputs::Repeated(3)).is_err());
        }
    }
}
