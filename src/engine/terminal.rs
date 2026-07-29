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

impl TerminalShell {
    pub fn new() -> Self {
        let mut shell = Self {
            output_history: Vec::new(),
            input_buffer: String::new(),
            command_history: Vec::new(),
            history_index: None,
            is_matrix_active: false,
        };

        shell.add_welcome_banner();
        shell
    }

    pub fn add_welcome_banner(&mut self) {
        self.output_history.push(ShellOutputLine::new("╔══════════════════════════════════════════════════════════════╗", OutputType::Banner));
        self.output_history.push(ShellOutputLine::new("║  PORTFOLIO SYSTEM OS (v2.4-WASM) - LINUX INTERACTIVE SHELL   ║", OutputType::Banner));
        self.output_history.push(ShellOutputLine::new("╚══════════════════════════════════════════════════════════════╝", OutputType::Banner));
        self.output_history.push(ShellOutputLine::new("Type 'help' to list commands or 'ls' to view virtual files.", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }

    pub fn prompt_prefix(&self) -> &'static str {
        "daniel@portfolio:~$ "
    }
}
