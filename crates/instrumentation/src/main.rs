use anyhow::Result;
use clap::Parser;
use inductir_instrumentation::{Pass, PassManager};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
struct Args {
    #[arg(value_enum)]
    pass: Pass,
    input: PathBuf,
    #[arg(short)]
    output: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let input = fs::read(args.input)?;
    let output = PassManager::new(&[args.pass]).run(&input)?;
    Ok(fs::write(args.output, output)?)
}
