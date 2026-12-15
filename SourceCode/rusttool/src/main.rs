use commands::{Command, CommandLine, CommandOption};

fn main()
{
    let strict_command = CommandOption::new("s", "strict", false);
    let options = vec![strict_command];
    let process_command =
        Command::with_options("process", options, "Process inboxes");
    let commands = vec![process_command];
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

fn process_inboxes(command: &Command)
{
    let strict = command.does_option_exist("s", "strict");
    let ignore_errors = !strict;

    let result = inboxes::process(ignore_errors);
    match result
    {
        Ok(_) => (),
        Err(e) =>
        {
            error_exit(&format!("Processing failed: {}", e), strict);
        }
    }
}

fn print_usage()
{
    eprintln!("Usage: rusttool <command> [options]");
    eprintln!();
    eprintln!("Commands:");
    eprintln!("  process          Process inboxes");
    eprintln!("    -s, --strict   Stop at the first error");
}

fn error_exit(message: &str, strict: bool)
{
    eprintln!("{}", message);
    if strict
    {
        std::process::exit(1);
    }
}
