use std::io::{self, Read, Write};
use std::process::ExitCode;

use field_survey_app::{MAX_INPUT_BYTES, survey_report};

mod document;

const HELP: &str = "Usage: field-survey-app < records.tsv\n\
    UTF-8, up to 1 MiB, no header. One record per line.\nroute<TAB>checkpoint<TAB>ok|issue|pending<TAB>note\n\
    Or: field-survey-app --document-v1 create|open|edit|search|export < input.json\n";

fn run() -> Result<String, String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let command = match args.as_slice() {
        [] => None,
        [arg] if arg == "--help" => return Ok(HELP.to_owned()),
        [mode, action] if mode == "--document-v1" => {
            Some(action.to_str().ok_or_else(|| HELP.trim_end().to_owned())?)
        }
        _ => return Err(HELP.trim_end().to_owned()),
    };
    let mut input = String::new();
    io::stdin()
        .lock()
        .take(MAX_INPUT_BYTES as u64 + 1)
        .read_to_string(&mut input)
        .map_err(|err| format!("cannot read UTF-8 input: {err}"))?;
    match command {
        None => survey_report(&input),
        Some(action) => document::run(action, &input).map_err(str::to_owned),
    }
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
            eprintln!("field-survey-app: {err}");
            ExitCode::from(2)
        }
    }
}
