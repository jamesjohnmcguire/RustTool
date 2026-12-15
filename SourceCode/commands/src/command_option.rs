#[derive(Clone, Debug)]
pub struct CommandOption
{
    pub short_name: String,
    pub long_name: String,
    pub requires_parameter: bool,
}

impl CommandOption
{
    pub fn new(
        short_name: &str,
        long_name: &str,
        requires_parameter: bool,
    ) -> Self
    {
        Self {
            short_name: short_name.to_string(),
            long_name: long_name.to_string(),
            requires_parameter,
        }
    }
}
