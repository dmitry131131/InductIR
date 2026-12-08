use crate::struct_field_null;
use anyhow::{Context as _, Result, anyhow};
use clap::ValueEnum;
use inkwell::{context::Context, memory_buffer::MemoryBuffer, module::Module};

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Pass {
    StructFieldNull,
}

impl std::fmt::Display for Pass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = self.to_possible_value().expect("Every pass has a CLI name");
        f.write_str(value.get_name())
    }
}

pub struct PassManager<'a> {
    passes: &'a [Pass],
}

impl<'a> PassManager<'a> {
    pub fn new(passes: &'a [Pass]) -> Self {
        Self { passes }
    }

    pub fn run(&self, bitcode: &[u8]) -> Result<Vec<u8>> {
        let context = Context::create();
        let buffer = MemoryBuffer::create_from_memory_range_copy(bitcode, "input.bc");

        let module = Module::parse_bitcode_from_buffer(&buffer, &context)
            .map_err(|error| anyhow!("{error}"))
            .context("Cannot parse LLVM 14 bitcode")?;

        module
            .verify()
            .map_err(|error| anyhow!("{error}"))
            .context("Invalid input module")?;

        for pass in self.passes {
            match pass {
                Pass::StructFieldNull => struct_field_null::run(&module)?,
            }
        }

        module
            .verify()
            .map_err(|error| anyhow!("{error}"))
            .context("Invalid instrumented module")?;

        Ok(module.write_bitcode_to_memory().as_slice().to_vec())
    }
}
