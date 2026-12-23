use pg_cli::run_cli_args;
use std::process;

fn main() {
    if let Err(err) = pg_store::disable_sqlite_memstatus() {
        eprintln!("error: {err}");
        process::exit(1);
    }

    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|s| s.to_string_lossy().into_owned())
        .collect();

    match run_cli_args(args) {
        Ok(out) => {
            if !out.is_empty() {
                println!("{out}");
            }
        }
        Err(err) => {
            eprintln!("error: {err}");
            process::exit(err.exit_code());
        }
    }
}
