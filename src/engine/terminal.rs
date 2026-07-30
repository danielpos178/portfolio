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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalAction {
    None,
    Exit,
    SetTheme(crate::renderer::palette::ThemePreset),
    OpenRepo(crate::data::models::Repository),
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
    pub current_dir: String,
}

impl TerminalShell {
    pub fn new() -> Self {
        let mut shell = Self {
            output_history: Vec::new(),
            input_buffer: String::new(),
            command_history: Vec::new(),
            history_index: None,
            is_matrix_active: false,
            current_dir: "~".to_string(),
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

    pub fn prompt_prefix(&self) -> String {
        format!("daniel@portfolio:{}$ ", self.current_dir)
    }

    pub fn push_history(&mut self, cmd: String) {
        if !cmd.trim().is_empty() {
            self.command_history.push(cmd);
        }
        self.history_index = None;
    }

    pub fn history_prev(&mut self) {
        if self.command_history.is_empty() {
            return;
        }
        let next_idx = match self.history_index {
            None => self.command_history.len().saturating_sub(1),
            Some(idx) => idx.saturating_sub(1),
        };
        self.history_index = Some(next_idx);
        if let Some(cmd) = self.command_history.get(next_idx) {
            self.input_buffer = cmd.clone();
        }
    }

    pub fn history_next(&mut self) {
        if let Some(idx) = self.history_index {
            if idx + 1 < self.command_history.len() {
                self.history_index = Some(idx + 1);
                self.input_buffer = self.command_history[idx + 1].clone();
            } else {
                self.history_index = None;
                self.input_buffer.clear();
            }
        }
    }

    pub fn push_char(&mut self, ch: char) {
        if self.input_buffer.len() < 120 {
            self.input_buffer.push(ch);
        }
    }

    pub fn pop_char(&mut self) {
        self.input_buffer.pop();
    }

    pub fn clear_input(&mut self) {
        self.input_buffer.clear();
        self.history_index = None;
    }

    pub fn auto_complete(&mut self) {
        let trimmed = self.input_buffer.trim_start();
        let commands = [
            "help", "ls", "dir", "cd", "pwd", "cat", "open", "view", "whoami", "neofetch", "skills", "theme",
            "matrix", "clear", "date", "echo", "ping", "sudo", "history", "exit",
        ];
        let files = ["skills.txt", "about.txt", "contact.txt", "readme.md", "projects/"];

        if trimmed.starts_with("cat ") {
            let arg = &trimmed[4..];
            for f in files {
                if f.starts_with(arg) {
                    self.input_buffer = format!("cat {}", f);
                    return;
                }
            }
        } else if trimmed.starts_with("cd ") {
            let arg = &trimmed[3..];
            for d in ["projects/", "..", "~", "/"] {
                if d.starts_with(arg) {
                    self.input_buffer = format!("cd {}", d);
                    return;
                }
            }
        } else if trimmed.starts_with("open ") || trimmed.starts_with("view ") {
            let prefix = if trimmed.starts_with("open ") { "open" } else { "view" };
            let arg = &trimmed[prefix.len() + 1..];
            for f in ["about.txt", "skills.txt", "contact.txt", "readme.md"] {
                if f.starts_with(arg) {
                    self.input_buffer = format!("{} {}", prefix, f);
                    return;
                }
            }
        } else {
            for c in commands {
                if c.starts_with(trimmed) {
                    self.input_buffer = c.to_string();
                    return;
                }
            }
        }
    }

    pub fn exec_help(&mut self) {
        self.output_history.push(ShellOutputLine::new("AVAILABLE SYSTEM COMMANDS:", OutputType::Banner));
        self.output_history.push(ShellOutputLine::new("  help         - Display this command reference table", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  ls / dir     - List virtual filesystem contents & projects", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  cd <dir>     - Change current virtual directory (~, projects, ..)", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  pwd          - Print absolute working directory path", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  cat <file>   - Read file content or project README in shell", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  open <repo>  - Open project modal preview in workspace UI", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  whoami       - Display developer bio & role identity", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  neofetch     - Display retro ASCII system hardware stats", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  skills       - Display technical proficiency breakdown table", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  theme [name] - Switch visual theme (sunset, tokyo, dracula, amber, matrix)", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  matrix       - Trigger falling digital rain code effect", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  clear        - Clear terminal screen buffer", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  date         - Print current system date and uptime", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  echo <text>  - Echo text string to console", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  ping <host>  - Simulate ICMP network ping test", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  sudo <cmd>   - Execute command with root privileges", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  history      - View recent command history list", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  exit / quit  - Close CLI terminal modal", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }

    pub fn exec_pwd(&mut self) {
        let abs_path = if self.current_dir == "~" {
            "/home/daniel"
        } else {
            "/home/daniel/projects"
        };
        self.output_history.push(ShellOutputLine::new(abs_path, OutputType::Info));
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }

    pub fn exec_cd(&mut self, target: &str) {
        let path = target.trim();
        if path.is_empty() || path == "~" || path == "/" || path == "/home/daniel" {
            self.current_dir = "~".to_string();
            return;
        }

        let clean_path = path.trim_end_matches('/');
        match clean_path {
            "projects" | "./projects" | "~/projects" | "/home/daniel/projects" => {
                self.current_dir = "~/projects".to_string();
            }
            ".." => {
                if self.current_dir == "~/projects" {
                    self.current_dir = "~".to_string();
                }
            }
            "." => {}
            "about.txt" | "skills.txt" | "contact.txt" | "readme.md" => {
                self.output_history.push(ShellOutputLine::new(format!("bash: cd: {}: Not a directory", path), OutputType::Error));
                self.output_history.push(ShellOutputLine::new("", OutputType::Info));
            }
            other => {
                self.output_history.push(ShellOutputLine::new(format!("bash: cd: {}: No such file or directory", other), OutputType::Error));
                self.output_history.push(ShellOutputLine::new("", OutputType::Info));
            }
        }
    }

    pub fn exec_ls(&mut self, args: &str, repos: &[crate::data::models::Repository]) {
        let parts: Vec<&str> = args.split_whitespace().collect();
        let long_format = parts.iter().any(|&p| p == "-l" || p == "-la" || p == "-al" || p == "-ll");
        let non_flag_target = parts.iter().find(|&&p| !p.starts_with('-')).copied().unwrap_or("");

        let target_dir = if non_flag_target.is_empty() {
            self.current_dir.as_str()
        } else if non_flag_target == "projects" || non_flag_target == "projects/" || non_flag_target == "./projects" {
            "~/projects"
        } else if non_flag_target == "." {
            self.current_dir.as_str()
        } else if non_flag_target == ".." {
            "~"
        } else if ["about.txt", "skills.txt", "contact.txt", "readme.md"].contains(&non_flag_target) {
            if long_format {
                self.output_history.push(ShellOutputLine::new("  -rw-r--r--  1 daniel daniel 1024 Jul 31 17:48 ".to_string() + non_flag_target, OutputType::Info));
            } else {
                self.output_history.push(ShellOutputLine::new(non_flag_target, OutputType::Info));
            }
            self.output_history.push(ShellOutputLine::new("", OutputType::Info));
            return;
        } else {
            self.output_history.push(ShellOutputLine::new(format!("ls: cannot access '{}': No such file or directory", non_flag_target), OutputType::Error));
            self.output_history.push(ShellOutputLine::new("", OutputType::Info));
            return;
        };

        if target_dir == "~" {
            self.output_history.push(ShellOutputLine::new("DIRECTORY LISTING (~/):", OutputType::Banner));
            if long_format {
                self.output_history.push(ShellOutputLine::new("  drwxr-xr-x  2 daniel daniel 4096 Jul 31 17:48  projects/", OutputType::Success));
                self.output_history.push(ShellOutputLine::new("  -rw-r--r--  1 daniel daniel 1024 Jul 31 17:48  about.txt", OutputType::Info));
                self.output_history.push(ShellOutputLine::new("  -rw-r--r--  1 daniel daniel 2048 Jul 31 17:48  skills.txt", OutputType::Info));
                self.output_history.push(ShellOutputLine::new("  -rw-r--r--  1 daniel daniel  512 Jul 31 17:48  contact.txt", OutputType::Info));
                self.output_history.push(ShellOutputLine::new("  -rw-r--r--  1 daniel daniel 4096 Jul 31 17:48  readme.md", OutputType::Info));
            } else {
                self.output_history.push(ShellOutputLine::new("  drwxr-xr-x  projects/   (All portfolio repositories)", OutputType::Success));
                self.output_history.push(ShellOutputLine::new("  -rw-r--r--  about.txt   (Developer identity & bio)", OutputType::Info));
                self.output_history.push(ShellOutputLine::new("  -rw-r--r--  skills.txt  (Technical proficiency table)", OutputType::Info));
                self.output_history.push(ShellOutputLine::new("  -rw-r--r--  contact.txt (Social links & contact info)", OutputType::Info));
                self.output_history.push(ShellOutputLine::new("  -rw-r--r--  readme.md   (System architecture spec)", OutputType::Info));
            }
        } else if target_dir == "~/projects" {
            self.output_history.push(ShellOutputLine::new("REPOSITORIES CATALOG (~/projects/):", OutputType::Banner));
            for r in repos.iter() {
                let lang = r.language.as_deref().unwrap_or("General");
                let line = if long_format {
                    format!("  -rw-r--r--  1 daniel daniel 4096 Jul 31 17:48  {:<22} [{}] (★ {} | ⑂ {})", r.name, r.formatted_platform(), r.stars, r.forks)
                } else {
                    format!("  - [{}] {:<22} ({})  ★ {} | ⑂ {}", r.formatted_platform(), r.name, lang, r.stars, r.forks)
                };
                self.output_history.push(ShellOutputLine::new(line, OutputType::Info));
            }
        }
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }

    pub fn exec_theme(&mut self, arg: &str, current_theme: crate::renderer::palette::ThemePreset) -> TerminalAction {
        use crate::renderer::palette::ThemePreset;
        let trimmed = arg.trim().to_lowercase();
        if trimmed.is_empty() {
            self.output_history.push(ShellOutputLine::new("THEME SELECTION:", OutputType::Banner));
            self.output_history.push(ShellOutputLine::new(format!("  Current Theme: {}", current_theme.label()), OutputType::Success));
            self.output_history.push(ShellOutputLine::new("  Available Presets:", OutputType::Info));
            self.output_history.push(ShellOutputLine::new("    - sunset  : SYNTHWAVE SUNSET", OutputType::Info));
            self.output_history.push(ShellOutputLine::new("    - tokyo   : TOKYO NIGHT", OutputType::Info));
            self.output_history.push(ShellOutputLine::new("    - dracula : DRACULA DUSK", OutputType::Info));
            self.output_history.push(ShellOutputLine::new("    - amber   : AMBER CRT", OutputType::Info));
            self.output_history.push(ShellOutputLine::new("    - matrix  : MATRIX STREAM", OutputType::Info));
            self.output_history.push(ShellOutputLine::new("  Usage: theme <preset_name> or 'theme cycle'", OutputType::Info));
            self.output_history.push(ShellOutputLine::new("", OutputType::Info));
            return TerminalAction::None;
        }

        let new_preset = match trimmed.as_str() {
            "sunset" | "synthwave" | "synthwave sunset" => Some(ThemePreset::SynthwaveSunset),
            "tokyo" | "tokyo night" => Some(ThemePreset::TokyoNight),
            "dracula" | "dracula dusk" => Some(ThemePreset::DraculaDusk),
            "amber" | "amber crt" | "crt" => Some(ThemePreset::AmberTerminal),
            "matrix" | "matrix stream" => Some(ThemePreset::MatrixStream),
            "cycle" | "next" => Some(current_theme.next()),
            _ => None,
        };

        if let Some(preset) = new_preset {
            self.output_history.push(ShellOutputLine::new(format!("Switched theme to {}", preset.label()), OutputType::Success));
            self.output_history.push(ShellOutputLine::new("", OutputType::Info));
            TerminalAction::SetTheme(preset)
        } else {
            self.output_history.push(ShellOutputLine::new(format!("Unknown theme preset '{}'. Type 'theme' to list options.", arg.trim()), OutputType::Error));
            self.output_history.push(ShellOutputLine::new("", OutputType::Info));
            TerminalAction::None
        }
    }

    pub fn exec_open(&mut self, arg: &str, repos: &[crate::data::models::Repository]) -> TerminalAction {
        let trimmed = arg.trim().to_lowercase();
        if trimmed.is_empty() {
            self.output_history.push(ShellOutputLine::new("open: missing project operand. Usage: open <repo_name>", OutputType::Error));
            self.output_history.push(ShellOutputLine::new("", OutputType::Info));
            return TerminalAction::None;
        }

        if let Some(r) = repos.iter().find(|r| r.name.to_lowercase() == trimmed || format!("projects/{}", r.name.to_lowercase()) == trimmed) {
            self.output_history.push(ShellOutputLine::new(format!("Opening project modal for '{}'...", r.name), OutputType::Success));
            self.output_history.push(ShellOutputLine::new("", OutputType::Info));
            TerminalAction::OpenRepo(r.clone())
        } else {
            self.output_history.push(ShellOutputLine::new(format!("open: project '{}' not found. Use 'ls' to see repository names.", arg.trim()), OutputType::Error));
            self.output_history.push(ShellOutputLine::new("", OutputType::Info));
            TerminalAction::None
        }
    }

    pub fn exec_whoami(&mut self) {
        self.output_history.push(ShellOutputLine::new("USER IDENTITY:", OutputType::Banner));
        self.output_history.push(ShellOutputLine::new("  User:       danielpos178", OutputType::Success));
        self.output_history.push(ShellOutputLine::new("  Role:       Systems & WebAssembly Engineer", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  Platforms:  GitHub (danielpos178) | Codeberg (danielpos178)", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  Focus:      Rust, WASM Engine Design, High-Performance Canvas Rendering", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("  Location:   Cyberspace / Terminal Shell", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }

    pub fn exec_neofetch(&mut self, frame_count: u64, repo_count: usize) {
        let total_sec = frame_count / 60;
        let hours = total_sec / 3600;
        let mins = (total_sec % 3600) / 60;
        let secs = total_sec % 60;
        let uptime_formatted = format!("{:02}h {:02}m {:02}s", hours, mins, secs);

        self.output_history.push(ShellOutputLine::new("         .---.        daniel@portfolio-wasm", OutputType::Banner));
        self.output_history.push(ShellOutputLine::new("        /     \\       ---------------------", OutputType::Banner));
        self.output_history.push(ShellOutputLine::new("       |  RUST |      OS: Portfolio Synthwave OS (v2.4-WASM)", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("       |  WASM |      Host: HTML5 2D Canvas Context", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("        \\     /       Kernel: Rust 1.80+ (wasm32-unknown-unknown)", OutputType::Info));
        self.output_history.push(ShellOutputLine::new(format!("         `---'        Uptime: {}", uptime_formatted), OutputType::Info));
        self.output_history.push(ShellOutputLine::new("                      Shell: WASM Interactive Shell", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("                      Terminal: xterm-256color (WASM Modal)", OutputType::Info));
        self.output_history.push(ShellOutputLine::new(format!("                      Packages: 5 Files, {} Repositories", repo_count), OutputType::Info));
        self.output_history.push(ShellOutputLine::new("                      Memory: Zero-Allocation Render Loop", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("                      Palette: ███ ███ ███ ███ ███ ███", OutputType::Success));
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }



    pub fn exec_cat(&mut self, filename: &str, repos: &[crate::data::models::Repository]) {
        let name_clean = filename.trim().to_lowercase();
        if name_clean.is_empty() {
            self.output_history.push(ShellOutputLine::new("cat: missing file operand. Usage: cat <file>", OutputType::Error));
            self.output_history.push(ShellOutputLine::new("", OutputType::Info));
            return;
        }

        if name_clean == "projects" || name_clean == "projects/" || name_clean == "./projects" {
            self.output_history.push(ShellOutputLine::new("cat: projects: Is a directory", OutputType::Error));
            self.output_history.push(ShellOutputLine::new("", OutputType::Info));
            return;
        }

        match name_clean.as_str() {
            "about.txt" | "about" => {
                self.output_history.push(ShellOutputLine::new("┌─────────────────────────────────────────────────────────────┐", OutputType::Banner));
                self.output_history.push(ShellOutputLine::new("│  FILE: ABOUT.TXT                                            │", OutputType::Banner));
                self.output_history.push(ShellOutputLine::new("└─────────────────────────────────────────────────────────────┘", OutputType::Banner));
                self.output_history.push(ShellOutputLine::new("High-performance software engineer focused on low-level systems,", OutputType::Info));
                self.output_history.push(ShellOutputLine::new("WASM rendering engines, and high-speed canvas interactive UIs.", OutputType::Info));
                self.output_history.push(ShellOutputLine::new("Building clean, zero-cost abstractions with Rust & WebAssembly.", OutputType::Info));
            }
            "contact.txt" | "contact" => {
                self.output_history.push(ShellOutputLine::new("┌─────────────────────────────────────────────────────────────┐", OutputType::Banner));
                self.output_history.push(ShellOutputLine::new("│  FILE: CONTACT.TXT                                          │", OutputType::Banner));
                self.output_history.push(ShellOutputLine::new("└─────────────────────────────────────────────────────────────┘", OutputType::Banner));
                self.output_history.push(ShellOutputLine::new("  GitHub:   https://github.com/danielpos178", OutputType::Success));
                self.output_history.push(ShellOutputLine::new("  Codeberg: https://codeberg.org/danielpos178", OutputType::Success));
                self.output_history.push(ShellOutputLine::new("  Email:    danielpos178@gmail.com", OutputType::Info));
            }
            "skills.txt" | "skills" => {
                self.exec_skills();
                return;
            }
            "readme.md" | "readme" => {
                self.output_history.push(ShellOutputLine::new("┌─────────────────────────────────────────────────────────────┐", OutputType::Banner));
                self.output_history.push(ShellOutputLine::new("│  FILE: README.MD                                            │", OutputType::Banner));
                self.output_history.push(ShellOutputLine::new("└─────────────────────────────────────────────────────────────┘", OutputType::Banner));
                self.output_history.push(ShellOutputLine::new("# Portfolio WASM Interactive Engine", OutputType::Success));
                self.output_history.push(ShellOutputLine::new("High-performance 2D Canvas web client compiled from Rust to WASM.", OutputType::Info));
                self.output_history.push(ShellOutputLine::new("Features custom GUI component layouts, live search, and interactive bash CLI.", OutputType::Info));
            }
            other => {
                let repo_target = other.strip_prefix("projects/").unwrap_or(other);
                if let Some(r) = repos.iter().find(|r| r.name.to_lowercase() == repo_target) {
                    self.output_history.push(ShellOutputLine::new("┌─────────────────────────────────────────────────────────────┐", OutputType::Banner));
                    self.output_history.push(ShellOutputLine::new(format!("│  PROJECT: {:<50} │", r.name), OutputType::Banner));
                    self.output_history.push(ShellOutputLine::new("└─────────────────────────────────────────────────────────────┘", OutputType::Banner));
                    self.output_history.push(ShellOutputLine::new(format!("  Platform: {} | Language: {}", r.formatted_platform(), r.language.as_deref().unwrap_or("General")), OutputType::Success));
                    self.output_history.push(ShellOutputLine::new(format!("  Metrics:  ★ {} Stars | ⑂ {} Forks", r.stars, r.forks), OutputType::Info));
                    self.output_history.push(ShellOutputLine::new(format!("  URL:      {}", r.html_url), OutputType::Info));
                    if let Some(ref d) = r.description {
                        self.output_history.push(ShellOutputLine::new(format!("  Summary:  {}", d), OutputType::Info));
                    }
                } else {
                    self.output_history.push(ShellOutputLine::new(format!("cat: {}: No such file or directory", filename), OutputType::Error));
                }
            }
        }
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }

    pub fn exec_skills(&mut self) {
        self.output_history.push(ShellOutputLine::new("TECHNICAL SKILLS MATRIX:", OutputType::Banner));
        for s in crate::engine::state::AppState::get_skills() {
            let bar_len = (s.level_pct as usize) / 5;
            let bar = "█".repeat(bar_len) + &"░".repeat(20 - bar_len);
            let line = format!("  {:<16} [{}] {}%", s.name, bar, s.level_pct);
            self.output_history.push(ShellOutputLine::new(line, OutputType::Success));
        }
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }

    pub fn exec_clear(&mut self) {
        self.output_history.clear();
        self.is_matrix_active = false;
    }

    pub fn exec_date(&mut self, args: &str, _frame_count: u64) {
        let utc = args.contains("-u") || args.contains("--utc");

        #[cfg(target_arch = "wasm32")]
        let date_str = {
            let now_ms = js_sys::Date::now();
            let date_obj = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(now_ms));
            if utc {
                String::from(date_obj.to_utc_string()).replace(',', "").replace("GMT", "UTC")
            } else {
                String::from(date_obj.to_string())
            }
        };

        #[cfg(not(target_arch = "wasm32"))]
        let date_str = {
            use std::time::{SystemTime, UNIX_EPOCH};
            let secs = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);

            let days_since_epoch = secs / 86400;
            let sec_in_day = secs % 86400;
            let hours = sec_in_day / 3600;
            let mins = (sec_in_day % 3600) / 60;
            let seconds = sec_in_day % 60;

            let days = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
            let day_name = days[(days_since_epoch % 7) as usize];

            let mut year = 1970;
            let mut d = days_since_epoch;
            loop {
                let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
                let days_in_year = if leap { 366 } else { 365 };
                if d < days_in_year {
                    break;
                }
                d -= days_in_year;
                year += 1;
            }

            let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
            let month_days = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
            let month_names = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
            let mut month = 0;
            let mut day_of_month = d + 1;
            for (m, &md) in month_days.iter().enumerate() {
                if day_of_month <= md {
                    month = m;
                    break;
                }
                day_of_month -= md;
            }

            let tz_str = if utc { "UTC" } else { "UTC" };
            format!("{} {} {:02} {:02}:{:02}:{:02} {} {}", day_name, month_names[month], day_of_month, hours, mins, seconds, tz_str, year)
        };

        self.output_history.push(ShellOutputLine::new(date_str, OutputType::Info));
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }

    pub fn exec_uptime(&mut self, frame_count: u64) {
        let total_sec = frame_count / 60;
        let hours = total_sec / 3600;
        let mins = (total_sec % 3600) / 60;
        let secs = total_sec % 60;

        #[cfg(target_arch = "wasm32")]
        let time_str = String::from(js_sys::Date::new_0().to_locale_time_string("en-US"));
        #[cfg(not(target_arch = "wasm32"))]
        let time_str = "17:48:23".to_string();

        let line = format!(" {} up {:02}:{:02}:{:02},  1 user,  load average: 0.04, 0.01, 0.00", time_str, hours, mins, secs);
        self.output_history.push(ShellOutputLine::new(line, OutputType::Info));
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }

    pub fn exec_echo(&mut self, text: &str) {
        let mut raw = text.trim();
        if (raw.starts_with('"') && raw.ends_with('"')) || (raw.starts_with('\'') && raw.ends_with('\'')) {
            if raw.len() >= 2 {
                raw = &raw[1..raw.len() - 1];
            }
        }

        let abs_pwd = if self.current_dir == "~" { "/home/daniel" } else { "/home/daniel/projects" };

        let expanded = raw
            .replace("$USER", "daniel")
            .replace("$SHELL", "/bin/wasm-bash")
            .replace("$OS", "Portfolio Synthwave OS (v2.4)")
            .replace("$TERM", "xterm-256color")
            .replace("$HOME", "/home/daniel")
            .replace("$PWD", abs_pwd)
            .replace("$LOCATION", "Cyberspace / Terminal Shell");

        self.output_history.push(ShellOutputLine::new(expanded, OutputType::Info));
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }

    pub fn exec_ping(&mut self, host: &str) {
        let target = if host.trim().is_empty() { "github.com" } else { host.trim() };
        let ip = match target.to_lowercase().as_str() {
            "github.com" | "www.github.com" => "140.82.121.4",
            "codeberg.org" | "www.codeberg.org" => "217.197.91.145",
            "localhost" | "127.0.0.1" => "127.0.0.1",
            "google.com" | "www.google.com" => "142.250.190.46",
            "rust-lang.org" | "www.rust-lang.org" => "13.225.103.111",
            _ => "192.168.1.104",
        };

        self.output_history.push(ShellOutputLine::new(format!("PING {} ({}) 56(84) bytes of data.", target, ip), OutputType::Info));
        self.output_history.push(ShellOutputLine::new(format!("64 bytes from {}: icmp_seq=1 ttl=64 time=1.42 ms", ip), OutputType::Success));
        self.output_history.push(ShellOutputLine::new(format!("64 bytes from {}: icmp_seq=2 ttl=64 time=0.98 ms", ip), OutputType::Success));
        self.output_history.push(ShellOutputLine::new(format!("64 bytes from {}: icmp_seq=3 ttl=64 time=1.15 ms", ip), OutputType::Success));
        self.output_history.push(ShellOutputLine::new(format!("--- {} ping statistics ---", target), OutputType::Banner));
        self.output_history.push(ShellOutputLine::new("3 packets transmitted, 3 received, 0% packet loss, time 2003ms", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("rtt min/avg/max/mdev = 0.980/1.183/1.420/0.181 ms", OutputType::Info));
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }

    pub fn exec_sudo(&mut self, cmd: &str) {
        let action = if cmd.trim().is_empty() { "su" } else { cmd.trim() };
        self.output_history.push(ShellOutputLine::new("[sudo] password for daniel: *********", OutputType::Prompt));
        self.output_history.push(ShellOutputLine::new("User daniel is not in the sudoers file. This incident will be reported.", OutputType::Error));
        self.output_history.push(ShellOutputLine::new(format!("Access denied: root privilege required for '{}'.", action), OutputType::Warning));
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }

    pub fn exec_history(&mut self, args: &str) {
        let trimmed = args.trim();
        if trimmed == "-c" || trimmed == "--clear" {
            self.command_history.clear();
            self.history_index = None;
            self.output_history.push(ShellOutputLine::new("Cleared command history buffer.", OutputType::Success));
            self.output_history.push(ShellOutputLine::new("", OutputType::Info));
            return;
        }

        self.output_history.push(ShellOutputLine::new("COMMAND HISTORY:", OutputType::Banner));
        if self.command_history.is_empty() {
            self.output_history.push(ShellOutputLine::new("  (history is empty)", OutputType::Info));
        } else {
            for (i, h) in self.command_history.iter().enumerate() {
                self.output_history.push(ShellOutputLine::new(format!("  {:3}  {}", i + 1, h), OutputType::Info));
            }
        }
        self.output_history.push(ShellOutputLine::new("", OutputType::Info));
    }

    pub fn exec_exit(&mut self) -> TerminalAction {
        self.output_history.push(ShellOutputLine::new("Logout - closing terminal session...", OutputType::Warning));
        TerminalAction::Exit
    }

    pub fn execute_current_command(
        &mut self,
        frame_count: u64,
        repos: &[crate::data::models::Repository],
        current_theme: crate::renderer::palette::ThemePreset,
    ) -> TerminalAction {
        let input = self.input_buffer.trim().to_string();
        let prompt_line = format!("{}{}", self.prompt_prefix(), input);
        self.output_history.push(ShellOutputLine::new(prompt_line, OutputType::Command));

        self.push_history(input.clone());
        self.input_buffer.clear();

        if input.is_empty() {
            return TerminalAction::None;
        }

        let parts: Vec<&str> = input.split_whitespace().collect();
        let cmd = parts[0].to_lowercase();
        let args = if parts.len() > 1 { parts[1..].join(" ") } else { String::new() };

        match cmd.as_str() {
            "help" | "?" => {
                self.exec_help();
                TerminalAction::None
            }
            "ls" | "dir" => {
                self.exec_ls(&args, repos);
                TerminalAction::None
            }
            "cd" => {
                self.exec_cd(&args);
                TerminalAction::None
            }
            "pwd" => {
                self.exec_pwd();
                TerminalAction::None
            }
            "cat" => {
                self.exec_cat(&args, repos);
                TerminalAction::None
            }
            "theme" => self.exec_theme(&args, current_theme),
            "open" | "view" => self.exec_open(&args, repos),
            "whoami" => {
                self.exec_whoami();
                TerminalAction::None
            }
            "neofetch" | "fetch" => {
                self.exec_neofetch(frame_count, repos.len());
                TerminalAction::None
            }
            "skills" => {
                self.exec_skills();
                TerminalAction::None
            }
            "clear" | "cls" => {
                self.exec_clear();
                TerminalAction::None
            }
            "date" => {
                self.exec_date(&args, frame_count);
                TerminalAction::None
            }
            "uptime" => {
                self.exec_uptime(frame_count);
                TerminalAction::None
            }
            "echo" => {
                self.exec_echo(&args);
                TerminalAction::None
            }
            "ping" => {
                self.exec_ping(&args);
                TerminalAction::None
            }
            "sudo" => {
                self.exec_sudo(&args);
                TerminalAction::None
            }
            "history" => {
                self.exec_history(&args);
                TerminalAction::None
            }
            "matrix" => {
                self.is_matrix_active = true;
                self.output_history.push(ShellOutputLine::new("Starting Matrix digital rain stream...", OutputType::Success));
                TerminalAction::None
            }
            "exit" | "quit" => self.exec_exit(),
            _ => {
                let err_msg = format!("bash: {}: command not found. Type 'help' for available commands.", cmd);
                self.output_history.push(ShellOutputLine::new(err_msg, OutputType::Error));
                self.output_history.push(ShellOutputLine::new("", OutputType::Info));
                TerminalAction::None
            }
        }
    }
}
