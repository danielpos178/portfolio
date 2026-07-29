#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputType {
    Prompt,
    Command,
    Info,
    Success,
    Warning,
    Error,
    Banner,
}

#[derive(Debug, Clone)]
pub struct ShellOutputLine {
    pub text: String,
    pub line_type: OutputType,
}

impl ShellOutputLine {
    pub fn new(text: impl Into<String>, line_type: OutputType) -> Self {
        Self {
            text: text.into(),
            line_type,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TerminalShell {
    pub output_history: Vec<ShellOutputLine>,
    pub input_buffer: String,
    pub command_history: Vec<String>,
    pub history_index: Option<usize>,
    pub is_matrix_active: bool,
}
