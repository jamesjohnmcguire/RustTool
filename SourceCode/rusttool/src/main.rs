use commands::{Command, CommandLine, CommandOption};

/// Parses the command line and runs the requested command.
fn main()
{
    let commands = get_commands();
    let arguments = std::env::args().collect::<Vec<String>>();

    let command_line = CommandLine::new(commands, arguments);

    if !command_line.valid_arguments
    {
        error_exit("Invalid arguments", true);
    }

    let command = match command_line.command
    {
        Some(command) => command,
        None =>
        {
            print_usage();
            std::process::exit(1);
        }
    };

    match command.name.as_str()
    {
        "process" => process_inboxes(&command),
        _ =>
        {
            print_usage();
            std::process::exit(1);
        }
    }
}

fn get_commands() -> Vec<Command>
{
    let strict_option = CommandOption::new("s", "strict", false);
    let dry_run_option = CommandOption::new("d", "dry-run", false);
    let options = vec![strict_option, dry_run_option];
    let process_command =
        Command::with_options("process", options, "Process inboxes");
    vec![process_command]
}

fn error_exit(message: &str, strict: bool)
{
    eprintln!("{}", message);
    if strict
    {
        std::process::exit(1);
    }
}

fn print_usage()
{
    eprintln!("Usage: rusttool <command> [options]");
    eprintln!();
    eprintln!("Commands:");
    eprintln!("  process          Process inboxes");
    eprintln!("    -s, --strict   Stop at the first error");
    eprintln!("    -d, --dry-run  Show what would be moved, without moving");
}

fn process_inboxes(command: &Command)
{
    let strict = command.does_option_exist("s", "strict");
    let ignore_errors = !strict;
    let dry_run = command.does_option_exist("d", "dry-run");

    let result = inboxes::process(ignore_errors, dry_run);
    match result
    {
        Ok(_) => (),
        Err(e) =>
        {
            error_exit(&format!("Processing failed: {}", e), strict);
        }
    }
}
