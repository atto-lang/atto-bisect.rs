mod input;
use std::io;
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}

use std::collections::BTreeSet;
fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let mut history = Vec::new();
    let mut ids = BTreeSet::new();
    for (line, f) in rows(input) {
        let [id, state] = f.as_slice() else {
            return Err(format!("line {line}: invalid probe record"));
        };
        if !matches!(*state, "pass" | "fail" | "unknown") || !ids.insert(*id) {
            return Err(format!("line {line}: invalid result or repeated ID"));
        }
        history.push((*id, *state));
    }
    if !matches!(history.first(), Some((_, "pass"))) || !matches!(history.last(), Some((_, "fail")))
    {
        return Err("expected pass and fail endpoints".into());
    }
    let low = history
        .iter()
        .rposition(|(_, state)| *state == "pass")
        .ok_or("missing passing bound")?;
    let high = history
        .iter()
        .position(|(_, state)| *state == "fail")
        .ok_or("missing failing bound")?;
    if low >= high {
        return Err("observations are not monotonic".into());
    }
    if high - low == 1 {
        return Ok(format!("first bad {}\n", history[high].0));
    }
    Ok(format!("probe {}\n", history[low + (high - low) / 2].0))
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if !args.is_empty() {
        eprintln!("unexpected arguments");
        return ExitCode::from(2);
    }
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| run(&input, &args));
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(
            run(include_str!("../../examples/input.txt"), &[]).unwrap(),
            "probe c\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("a pass\nb fail\nc pass\nd fail", &[]).is_err());
    }
}
