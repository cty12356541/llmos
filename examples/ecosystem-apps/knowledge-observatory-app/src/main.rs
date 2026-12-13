use std::io::{self, Read, Write};
use std::process::ExitCode;

use knowledge_observatory_app::{MAX_INPUT_BYTES, knowledge_index};

const HELP: &str = "Usage: knowledge-observatory-app < records.tsv\n\
    UTF-8, up to 1 MiB, no header. One record per line.\nid<TAB>title<TAB>text\n";

fn run() -> Result<String, String> {
    let mut args = std::env::args_os().skip(1);
    if let Some(arg) = args.next() {
        if arg == "--help" && args.next().is_none() {
            return Ok(HELP.to_owned());
        }
        return Err(HELP.trim_end().to_owned());
    }
    let mut input = String::new();
    io::stdin()
        .lock()
        .take(MAX_INPUT_BYTES as u64 + 1)
        .read_to_string(&mut input)
        .map_err(|err| format!("cannot read UTF-8 input: {err}"))?;
    knowledge_index(&input)
}

fn main() -> ExitCode {
    let result = run().and_then(|output| {
        io::stdout()
            .lock()
            .write_all(output.as_bytes())
            .map_err(|err| err.to_string())
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("knowledge-observatory-app: {err}");
            ExitCode::from(2)
        }
    }
}
