use std::io::{self, Read, Write};
use std::process::ExitCode;

use field_survey_app::{MAX_INPUT_BYTES, survey_report};

const HELP: &str = "Usage: field-survey-app < records.tsv\n\
    UTF-8, up to 1 MiB, no header. One record per line.\nroute<TAB>checkpoint<TAB>ok|issue|pending<TAB>note\n";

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
    survey_report(&input)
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
