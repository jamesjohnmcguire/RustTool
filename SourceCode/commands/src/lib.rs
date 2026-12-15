mod command;
mod command_line;
mod command_option;

pub use command::Command;
pub use command_line::CommandLine;
pub use command_option::CommandOption;

#[cfg(test)]
mod tests
{
    use super::*;

    fn make_args(args: &[&str]) -> Vec<String>
    {
        let mut v = vec!["program".to_string()];
        v.extend(args.iter().map(|s| s.to_string()));
        v
    }

    #[test]
    fn empty_args_with_default_command()
    {
        let commands = vec![Command::new("")];
        let cl = CommandLine::new(commands, make_args(&[]));
        assert!(cl.valid_arguments);
        assert!(cl.command.is_some());
    }

    #[test]
    fn named_command_matched()
    {
        let commands = vec![Command::new("help"), Command::new("process")];
        let cl = CommandLine::new(commands, make_args(&["process"]));
        assert!(cl.valid_arguments);
        assert_eq!(cl.command.as_ref().unwrap().name, "process");
    }

    #[test]
    fn unknown_command_no_default()
    {
        let commands = vec![Command::new("help")];
        let cl = CommandLine::new(commands, make_args(&["unknown"]));
        assert!(!cl.valid_arguments);
        assert!(cl.command.is_none());
    }

    #[test]
    fn short_option_parsed()
    {
        let options = vec![CommandOption::new("s", "strict", false)];
        let commands = vec![Command::with_options("", options, "default")];
        let cl = CommandLine::new(commands, make_args(&["-s"]));
        assert!(cl.valid_arguments);
        let cmd = cl.command.as_ref().unwrap();
        assert!(cmd.does_option_exist("s", "strict"));
    }

    #[test]
    fn long_option_parsed()
    {
        let options = vec![CommandOption::new("s", "strict", false)];
        let commands = vec![Command::with_options("", options, "default")];
        let cl = CommandLine::new(commands, make_args(&["--strict"]));
        assert!(cl.valid_arguments);
        let cmd = cl.command.as_ref().unwrap();
        assert!(cmd.does_option_exist("s", "strict"));
    }

    #[test]
    fn option_with_parameter()
    {
        let options = vec![CommandOption::new("o", "output", true)];
        let commands = vec![Command::with_options("", options, "default")];
        let cl =
            CommandLine::new(commands, make_args(&["--output", "/tmp/out"]));
        assert!(cl.valid_arguments);
        let cmd = cl.command.as_ref().unwrap();
        assert!(cmd.does_option_exist("o", "output"));
        assert_eq!(cmd.get_option_value("output"), Some("/tmp/out"));
    }

    #[test]
    fn positional_parameters()
    {
        let commands = vec![Command::new("")];
        let cl =
            CommandLine::new(commands, make_args(&["file1.txt", "file2.txt"]));
        assert!(cl.valid_arguments);
        let cmd = cl.command.as_ref().unwrap();
        assert_eq!(cmd.parameters, vec!["file1.txt", "file2.txt"]);
    }

    #[test]
    fn unknown_option_invalidates()
    {
        let commands = vec![Command::new("")];
        let cl = CommandLine::new(commands, make_args(&["--unknown"]));
        assert!(!cl.valid_arguments);
    }

    #[test]
    fn named_command_with_options()
    {
        let options = vec![CommandOption::new("v", "verbose", false)];
        let commands = vec![Command::with_options("run", options, "Run task")];
        let cl = CommandLine::new(
            commands,
            make_args(&["run", "--verbose", "arg1"]),
        );
        assert!(cl.valid_arguments);
        let cmd = cl.command.as_ref().unwrap();
        assert_eq!(cmd.name, "run");
        assert!(cmd.does_option_exist("v", "verbose"));
        assert_eq!(cmd.parameters, vec!["arg1"]);
    }

    #[test]
    fn option_absent_returns_false()
    {
        let options = vec![CommandOption::new("s", "strict", false)];
        let commands = vec![Command::with_options("", options, "default")];
        let cl = CommandLine::new(commands, make_args(&[]));
        assert!(cl.valid_arguments);
        let cmd = cl.command.as_ref().unwrap();
        assert!(!cmd.does_option_exist("s", "strict"));
    }

    #[test]
    fn short_option_with_parameter()
    {
        let options = vec![CommandOption::new("o", "output", true)];
        let commands = vec![Command::with_options("", options, "default")];
        let cl = CommandLine::new(commands, make_args(&["-o", "/tmp/out"]));
        assert!(cl.valid_arguments);
        let cmd = cl.command.as_ref().unwrap();
        assert_eq!(cmd.get_option_value("output"), Some("/tmp/out"));
    }

    #[test]
    fn completely_empty_args()
    {
        let commands = vec![Command::new("")];
        let cl = CommandLine::new(commands, Vec::new());
        assert!(cl.valid_arguments);
        assert!(cl.command.is_some());
    }
}
