use std::collections::HashMap;

use crate::CommandOption;

#[derive(Clone, Debug)]
pub struct Command
{
    pub name: String,
    pub description: String,
    pub options: Vec<CommandOption>,
    pub parameters: Vec<String>,
    pub(crate) parsed_options: HashMap<String, Option<String>>,
}

impl Command
{
    pub fn new(name: &str) -> Self
    {
        Self {
            name: name.to_string(),
            description: String::new(),
            options: Vec::new(),
            parameters: Vec::new(),
            parsed_options: HashMap::new(),
        }
    }

    pub fn does_option_exist(&self, short_name: &str, long_name: &str) -> bool
    {
        self.parsed_options.contains_key(long_name)
            || self.parsed_options.contains_key(short_name)
    }

    pub fn get_option_value(&self, long_name: &str) -> Option<&str>
    {
        self.parsed_options
            .get(long_name)
            .and_then(|v| v.as_deref())
    }

    pub fn with_options(
        name: &str,
        options: Vec<CommandOption>,
        description: &str,
    ) -> Self
    {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            options,
            parameters: Vec::new(),
            parsed_options: HashMap::new(),
        }
    }

    pub(crate) fn find_option_by_long(
        &self,
        long: &str,
    ) -> Option<&CommandOption>
    {
        self.options.iter().find(|o| o.long_name == long)
    }

    pub(crate) fn find_option_by_short(
        &self,
        short: &str,
    ) -> Option<&CommandOption>
    {
        self.options.iter().find(|o| o.short_name == short)
    }
}
