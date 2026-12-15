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

    let command_ref = command_line.command.as_ref();

    let strict =
        command_ref.map_or(false, |cmd| cmd.does_option_exist("s", "strict"));

    let ignore_errors = !strict;

    match inboxes::process(ignore_errors)
    {
        Ok(_) => (),
        Err(e) =>
        {
            error_exit(&format!("Processing failed: {}", e), strict);
        }
    }
}

fn error_exit(message: &str, strict: bool)
{
    eprintln!("{}", message);
    if strict
    {
        std::process::exit(1);
    }
}
