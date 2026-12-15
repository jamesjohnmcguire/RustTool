use crate::Command;

pub struct CommandLine
{
    pub command: Option<Command>,
    pub valid_arguments: bool,
}

impl CommandLine
{
    pub fn new(commands: Vec<Command>, args: Vec<String>) -> Self
    {
        let args = if !args.is_empty()
        {
            args[1..].to_vec()
        }
        else
        {
            Vec::new()
        };

        let mut valid = true;
        let mut matched_command: Option<Command> = None;
        let mut remaining_args = &args[..];

        let first_argument = args.first();
        if let Some(first) = first_argument
        {
            let is_option = first.starts_with('-');
            if !is_option
            {
                let found_command = commands.iter().find(|c| c.name == *first);
                if let Some(cmd) = found_command
                {
                    matched_command = Some(cmd.clone());
                    remaining_args = &args[1..];
                }
            }
        }

        if matched_command.is_none()
        {
            let default_command = commands.iter().find(|c| c.name.is_empty());
            if let Some(default) = default_command
            {
                matched_command = Some(default.clone());
            }
        }

        if let Some(ref mut command) = matched_command
        {
            let mut i = 0;
            while i < remaining_args.len()
            {
                let arg = &remaining_args[i];

                if let Some(long) = arg.strip_prefix("--")
                {
                    if let Some(opt) = command.find_option_by_long(long)
                    {
                        if opt.requires_parameter
                        {
                            let value = remaining_args.get(i + 1).cloned();
                            command
                                .parsed_options
                                .insert(long.to_string(), value);
                            i += 2;
                        }
                        else
                        {
                            command
                                .parsed_options
                                .insert(long.to_string(), None);
                            i += 1;
                        }
                    }
                    else
                    {
                        valid = false;
                        i += 1;
                    }
                }
                else if let Some(short) = arg.strip_prefix('-')
                {
                    if let Some(opt) = command.find_option_by_short(short)
                    {
                        if opt.requires_parameter
                        {
                            let value = remaining_args.get(i + 1).cloned();
                            command
                                .parsed_options
                                .insert(opt.long_name.clone(), value);
                            i += 2;
                        }
                        else
                        {
                            command
                                .parsed_options
                                .insert(opt.long_name.clone(), None);
                            i += 1;
                        }
                    }
                    else
                    {
                        valid = false;
                        i += 1;
                    }
                }
                else
                {
                    command.parameters.push(arg.clone());
                    i += 1;
                }
            }
        }
        else if !args.is_empty()
        {
            valid = false;
        }

        Self {
            command: matched_command,
            valid_arguments: valid,
        }
    }
}
