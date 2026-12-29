/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Uwe Martin
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
 * SOFTWARE.
 */

//! Dual-mode CLI and interactive TUI utility for managing AquariumControl REST API users.
//!
//! Connects to MariaDB using the `[sql_interface]` section of ``aquarium_control.toml``
//! (defaulting to ``/etc/aquarium_control/aquarium_control.toml``) and manages salted
//! bcrypt credentials in the ``users`` table.
//!
//! * **Interactive TUI mode** (default when run without a subcommand, or via ``aquarium_users tui``)
//! * **Scriptable CLI mode** (``list``, ``add``, ``passwd``, ``delete``, ``verify``)

#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

use aquarium_control::database::sql_interface_users::{
    SqlInterfaceUsers, UserManagementError, UserStore,
};
use aquarium_control::utilities::config::ConfigData;
use clap::{Parser, Subcommand};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::{Frame, Terminal};
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::ExitCode;

/// Default configuration file path matching ``aquarium_control`` and ``aquarium_commissioning``.
const DEFAULT_CONFIG_PATH: &str = "/etc/aquarium_control/aquarium_control.toml";

/// AquariumControl user account manager (CLI & interactive TUI).
#[derive(Debug, Parser, PartialEq, Eq)]
#[command(
    name = "aquarium_users",
    version,
    about = "Manage AquariumControl REST API user accounts in MariaDB (CLI & TUI)"
)]
struct Cli {
    /// Path to `aquarium_control.toml` containing `[sql_interface]` database settings.
    #[arg(short, long, default_value = DEFAULT_CONFIG_PATH, global = true)]
    config: String,

    /// Subcommand to execute. Omit to launch the interactive TUI.
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand, PartialEq, Eq)]
enum Commands {
    /// Launch the interactive terminal user interface (default when no subcommand is given).
    Tui,
    /// List all registered REST API usernames.
    List,
    /// Create a new REST API user with a salted bcrypt password hash.
    Add {
        /// Username to create.
        username: String,
        /// Read password from stdin instead of prompting interactively (for scripts).
        #[arg(long)]
        password_stdin: bool,
    },
    /// Change the password of an existing user.
    Passwd {
        /// Username whose password will be updated.
        username: String,
        /// Read new password from stdin instead of prompting interactively (for scripts).
        #[arg(long)]
        password_stdin: bool,
    },
    /// Delete an existing user account.
    Delete {
        /// Username to delete.
        username: String,
        /// Skip interactive deletion confirmation prompt.
        #[arg(short, long)]
        yes: bool,
    },
    /// Verify a user's password against the stored bcrypt hash (exit 0 on match, 1 otherwise).
    Verify {
        /// Username to verify.
        username: String,
        /// Read password from stdin instead of prompting interactively (for scripts).
        #[arg(long)]
        password_stdin: bool,
    },
}

/// Loads ``ConfigData`` from the specified TOML file path.
// [impl->SW_REQ__tools__user_management_cli_tui]
fn load_config(path: &str) -> Result<ConfigData, String> {
    if !Path::new(path).is_file() {
        return Err(format!("Configuration file not found: {path}"));
    }
    let content =
        fs::read_to_string(path).map_err(|e| format!("Failed to read config '{path}': {e}"))?;
    toml::from_str::<ConfigData>(&content)
        .map_err(|e| format!("Failed to parse TOML config '{path}': {e}"))
}

/// Reads a single password line from an arbitrary buffered reader (trims trailing CR/LF).
fn read_line_trimmed<R: BufRead>(reader: &mut R) -> Result<String, String> {
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|e| format!("Failed to read input: {e}"))?;
    Ok(line.trim_end_matches(['\r', '\n']).to_string())
}

/// Prompts for a password (either via stdin when `from_stdin` is true, or hidden TTY prompt).
fn read_password_cli<R: BufRead>(
    prompt: &str,
    confirm: bool,
    from_stdin: bool,
    stdin_reader: &mut R,
) -> Result<String, String> {
    if from_stdin {
        return read_line_trimmed(stdin_reader);
    }
    let first = rpassword::prompt_password(prompt)
        .map_err(|e| format!("Failed to read password from terminal: {e}"))?;
    if confirm {
        let second = rpassword::prompt_password("Confirm password: ")
            .map_err(|e| format!("Failed to read password confirmation: {e}"))?;
        if first != second {
            return Err("Passwords do not match.".to_string());
        }
    }
    Ok(first)
}

/// Prompts for a yes/no confirmation on stdin when deleting a user via CLI without `--yes`.
fn confirm_delete_cli<R: BufRead, W: Write>(
    username: &str,
    reader: &mut R,
    writer: &mut W,
) -> Result<bool, String> {
    write!(writer, "Delete user '{username}'? [y/N]: ")
        .and_then(|_| writer.flush())
        .map_err(|e| format!("I/O error: {e}"))?;
    let answer = read_line_trimmed(reader)?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

/// Executes a non-TUI CLI subcommand against any [`UserStore`] implementation.
// [impl->SW_REQ__tools__user_management_cli_tui]
fn execute_cli_command<S: UserStore, R: BufRead, W: Write>(
    command: Commands,
    store: &mut S,
    stdin_reader: &mut R,
    stdout_writer: &mut W,
) -> Result<bool, String> {
    match command {
        Commands::Tui => Err("Internal error: TUI command must be dispatched to run_tui".into()),
        Commands::List => {
            let users = store.list_users().map_err(|e| e.to_string())?;
            if users.is_empty() {
                writeln!(stdout_writer, "(no users configured)")
                    .map_err(|e| format!("I/O error: {e}"))?;
            } else {
                for user in users {
                    writeln!(stdout_writer, "{user}").map_err(|e| format!("I/O error: {e}"))?;
                }
            }
            Ok(true)
        }
        Commands::Add {
            username,
            password_stdin,
        } => {
            let password = read_password_cli(
                &format!("Password for '{username}': "),
                true,
                password_stdin,
                stdin_reader,
            )?;
            store
                .create_user(&username, &password)
                .map_err(|e| e.to_string())?;
            writeln!(stdout_writer, "User '{username}' created.")
                .map_err(|e| format!("I/O error: {e}"))?;
            Ok(true)
        }
        Commands::Passwd {
            username,
            password_stdin,
        } => {
            let password = read_password_cli(
                &format!("New password for '{username}': "),
                true,
                password_stdin,
                stdin_reader,
            )?;
            store
                .update_password(&username, &password)
                .map_err(|e| e.to_string())?;
            writeln!(stdout_writer, "Password updated for user '{username}'.")
                .map_err(|e| format!("I/O error: {e}"))?;
            Ok(true)
        }
        Commands::Delete { username, yes } => {
            if !yes && !confirm_delete_cli(&username, stdin_reader, stdout_writer)? {
                writeln!(stdout_writer, "Aborted.").map_err(|e| format!("I/O error: {e}"))?;
                return Ok(false);
            }
            store.delete_user(&username).map_err(|e| e.to_string())?;
            writeln!(stdout_writer, "User '{username}' deleted.")
                .map_err(|e| format!("I/O error: {e}"))?;
            Ok(true)
        }
        Commands::Verify {
            username,
            password_stdin,
        } => {
            let password = read_password_cli(
                &format!("Password for '{username}': "),
                false,
                password_stdin,
                stdin_reader,
            )?;
            let valid = store
                .verify_user(&username, &password)
                .map_err(|e| e.to_string())?;
            if valid {
                writeln!(stdout_writer, "Credentials valid for user '{username}'.")
                    .map_err(|e| format!("I/O error: {e}"))?;
                Ok(true)
            } else {
                writeln!(stdout_writer, "Invalid password for user '{username}'.")
                    .map_err(|e| format!("I/O error: {e}"))?;
                Ok(false)
            }
        }
    }
}

// ============================================================================
// Interactive TUI (ratatui + crossterm)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
enum StatusLevel {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum InputMode {
    Normal,
    AddUser {
        username: String,
        password: String,
        confirm: String,
        active_field: usize,
    },
    ChangePassword {
        username: String,
        password: String,
        confirm: String,
        active_field: usize,
    },
    VerifyPassword {
        username: String,
        password: String,
    },
    ConfirmDelete {
        username: String,
    },
}

/// Interactive TUI state machine backed by any [`UserStore`].
struct TuiApp<S: UserStore> {
    store: S,
    db_label: String,
    users: Vec<String>,
    list_state: ListState,
    mode: InputMode,
    status_message: String,
    status_level: StatusLevel,
    should_quit: bool,
}

impl<S: UserStore> TuiApp<S> {
    /// Creates a new TUI session and loads the initial user list from the store.
    // [impl->SW_REQ__tools__user_management_cli_tui]
    fn new(store: S, db_label: String) -> Result<Self, UserManagementError> {
        let mut app = Self {
            store,
            db_label,
            users: Vec::new(),
            list_state: ListState::default(),
            mode: InputMode::Normal,
            status_message: "Ready. Press [a] to add a user or [q] to quit.".to_string(),
            status_level: StatusLevel::Info,
            should_quit: false,
        };
        app.refresh_users(None)?;
        Ok(app)
    }

    fn refresh_users(&mut self, select_name: Option<&str>) -> Result<(), UserManagementError> {
        let previously_selected = select_name
            .map(str::to_string)
            .or_else(|| self.selected_user().map(str::to_string));
        self.users = self.store.list_users()?;
        if self.users.is_empty() {
            self.list_state.select(None);
        } else if let Some(target) = previously_selected {
            if let Some(pos) = self.users.iter().position(|u| u == &target) {
                self.list_state.select(Some(pos));
            } else {
                self.list_state.select(Some(0));
            }
        } else {
            self.list_state.select(Some(0));
        }
        Ok(())
    }

    fn selected_user(&self) -> Option<&str> {
        self.list_state
            .selected()
            .and_then(|idx| self.users.get(idx))
            .map(String::as_str)
    }

    fn set_status(&mut self, level: StatusLevel, msg: impl Into<String>) {
        self.status_level = level;
        self.status_message = msg.into();
    }

    fn move_selection(&mut self, delta: isize) {
        if self.users.is_empty() {
            self.list_state.select(None);
            return;
        }
        let len = self.users.len() as isize;
        let current = self.list_state.selected().unwrap_or(0) as isize;
        let next = (current + delta).rem_euclid(len) as usize;
        self.list_state.select(Some(next));
    }

    /// Processes a single keyboard event and updates TUI state accordingly.
    // [impl->SW_REQ__tools__user_management_cli_tui]
    fn handle_key(&mut self, key: KeyEvent) {
        if key.kind == KeyEventKind::Release {
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }

        match &mut self.mode {
            InputMode::Normal => self.handle_normal_key(key.code),
            InputMode::AddUser { .. } => self.handle_add_user_key(key.code),
            InputMode::ChangePassword { .. } => self.handle_change_password_key(key.code),
            InputMode::VerifyPassword { .. } => self.handle_verify_password_key(key.code),
            InputMode::ConfirmDelete { .. } => self.handle_confirm_delete_key(key.code),
        }
    }

    fn handle_normal_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Char('a') => {
                self.mode = InputMode::AddUser {
                    username: String::new(),
                    password: String::new(),
                    confirm: String::new(),
                    active_field: 0,
                };
                self.set_status(StatusLevel::Info, "Enter new user details (Esc to cancel).");
            }
            KeyCode::Char('p') => {
                if let Some(name) = self.selected_user().map(str::to_string) {
                    self.mode = InputMode::ChangePassword {
                        username: name.clone(),
                        password: String::new(),
                        confirm: String::new(),
                        active_field: 0,
                    };
                    self.set_status(
                        StatusLevel::Info,
                        format!("Enter new password for '{name}' (Esc to cancel)."),
                    );
                } else {
                    self.set_status(StatusLevel::Error, "No user selected.");
                }
            }
            KeyCode::Char('v') => {
                if let Some(name) = self.selected_user().map(str::to_string) {
                    self.mode = InputMode::VerifyPassword {
                        username: name.clone(),
                        password: String::new(),
                    };
                    self.set_status(
                        StatusLevel::Info,
                        format!("Enter password to verify for '{name}' (Esc to cancel)."),
                    );
                } else {
                    self.set_status(StatusLevel::Error, "No user selected.");
                }
            }
            KeyCode::Char('d') | KeyCode::Delete => {
                if let Some(name) = self.selected_user().map(str::to_string) {
                    self.mode = InputMode::ConfirmDelete {
                        username: name.clone(),
                    };
                    self.set_status(
                        StatusLevel::Info,
                        format!("Confirm deletion of user '{name}' ([y] / [n])."),
                    );
                } else {
                    self.set_status(StatusLevel::Error, "No user selected.");
                }
            }
            KeyCode::Char('r') => match self.refresh_users(None) {
                Ok(()) => self.set_status(StatusLevel::Info, "User list refreshed."),
                Err(e) => self.set_status(StatusLevel::Error, e.to_string()),
            },
            _ => {}
        }
    }

    fn handle_add_user_key(&mut self, code: KeyCode) {
        let mut submit_data: Option<(String, String, String)> = None;
        let mut cancel = false;

        if let InputMode::AddUser {
            username,
            password,
            confirm,
            active_field,
        } = &mut self.mode
        {
            match code {
                KeyCode::Esc => cancel = true,
                KeyCode::Tab | KeyCode::Down => {
                    *active_field = (*active_field + 1) % 3;
                }
                KeyCode::BackTab | KeyCode::Up => {
                    *active_field = (*active_field + 2) % 3;
                }
                KeyCode::Enter => {
                    if *active_field < 2 {
                        *active_field += 1;
                    } else {
                        submit_data = Some((username.clone(), password.clone(), confirm.clone()));
                    }
                }
                KeyCode::Backspace => match *active_field {
                    0 => {
                        username.pop();
                    }
                    1 => {
                        password.pop();
                    }
                    _ => {
                        confirm.pop();
                    }
                },
                KeyCode::Char(c) => match *active_field {
                    0 => username.push(c),
                    1 => password.push(c),
                    _ => confirm.push(c),
                },
                _ => {}
            }
        }

        if cancel {
            self.mode = InputMode::Normal;
            self.set_status(StatusLevel::Info, "Add user cancelled.");
            return;
        }

        if let Some((username, password, confirm)) = submit_data {
            if password != confirm {
                self.set_status(StatusLevel::Error, "Passwords do not match.");
                return;
            }
            match self.store.create_user(&username, &password) {
                Ok(()) => {
                    self.mode = InputMode::Normal;
                    let _ = self.refresh_users(Some(&username));
                    self.set_status(StatusLevel::Success, format!("User '{username}' created."));
                }
                Err(e) => self.set_status(StatusLevel::Error, e.to_string()),
            }
        }
    }

    fn handle_change_password_key(&mut self, code: KeyCode) {
        let mut submit_data: Option<(String, String, String)> = None;
        let mut cancel = false;

        if let InputMode::ChangePassword {
            username,
            password,
            confirm,
            active_field,
        } = &mut self.mode
        {
            match code {
                KeyCode::Esc => cancel = true,
                KeyCode::Tab | KeyCode::BackTab | KeyCode::Up | KeyCode::Down => {
                    *active_field = (*active_field + 1) % 2;
                }
                KeyCode::Enter => {
                    if *active_field == 0 {
                        *active_field = 1;
                    } else {
                        submit_data = Some((username.clone(), password.clone(), confirm.clone()));
                    }
                }
                KeyCode::Backspace => {
                    if *active_field == 0 {
                        password.pop();
                    } else {
                        confirm.pop();
                    }
                }
                KeyCode::Char(c) => {
                    if *active_field == 0 {
                        password.push(c);
                    } else {
                        confirm.push(c);
                    }
                }
                _ => {}
            }
        }

        if cancel {
            self.mode = InputMode::Normal;
            self.set_status(StatusLevel::Info, "Password update cancelled.");
            return;
        }

        if let Some((username, password, confirm)) = submit_data {
            if password != confirm {
                self.set_status(StatusLevel::Error, "Passwords do not match.");
                return;
            }
            match self.store.update_password(&username, &password) {
                Ok(()) => {
                    self.mode = InputMode::Normal;
                    self.set_status(
                        StatusLevel::Success,
                        format!("Password updated for user '{username}'."),
                    );
                }
                Err(e) => self.set_status(StatusLevel::Error, e.to_string()),
            }
        }
    }

    fn handle_verify_password_key(&mut self, code: KeyCode) {
        let mut submit_data: Option<(String, String)> = None;
        let mut cancel = false;

        if let InputMode::VerifyPassword { username, password } = &mut self.mode {
            match code {
                KeyCode::Esc => cancel = true,
                KeyCode::Enter => submit_data = Some((username.clone(), password.clone())),
                KeyCode::Backspace => {
                    password.pop();
                }
                KeyCode::Char(c) => password.push(c),
                _ => {}
            }
        }

        if cancel {
            self.mode = InputMode::Normal;
            self.set_status(StatusLevel::Info, "Verification cancelled.");
            return;
        }

        if let Some((username, password)) = submit_data {
            self.mode = InputMode::Normal;
            match self.store.verify_user(&username, &password) {
                Ok(true) => self.set_status(
                    StatusLevel::Success,
                    format!("Credentials valid for user '{username}'."),
                ),
                Ok(false) => self.set_status(
                    StatusLevel::Error,
                    format!("Invalid password for user '{username}'."),
                ),
                Err(e) => self.set_status(StatusLevel::Error, e.to_string()),
            }
        }
    }

    fn handle_confirm_delete_key(&mut self, code: KeyCode) {
        let username = match &self.mode {
            InputMode::ConfirmDelete { username } => username.clone(),
            _ => return,
        };

        match code {
            KeyCode::Char('y') | KeyCode::Char('Y') => {
                self.mode = InputMode::Normal;
                match self.store.delete_user(&username) {
                    Ok(()) => {
                        let _ = self.refresh_users(None);
                        self.set_status(
                            StatusLevel::Success,
                            format!("User '{username}' deleted."),
                        );
                    }
                    Err(e) => self.set_status(StatusLevel::Error, e.to_string()),
                }
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                self.mode = InputMode::Normal;
                self.set_status(StatusLevel::Info, "Deletion cancelled.");
            }
            _ => {}
        }
    }

    /// Renders the full TUI layout and active modal dialog (if any).
    // [impl->SW_REQ__tools__user_management_cli_tui]
    fn render(&mut self, frame: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(8),
                Constraint::Length(3),
                Constraint::Length(3),
            ])
            .split(frame.area());

        // Header
        let header = Paragraph::new(Line::from(vec![
            Span::styled(
                " AquariumControl User Manager ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(format!(
                "| DB: {} | Users: {}",
                self.db_label,
                self.users.len()
            )),
        ]))
        .block(Block::default().borders(Borders::ALL).title("Overview"));
        frame.render_widget(header, chunks[0]);

        // User list
        if self.users.is_empty() {
            let empty = Paragraph::new(
                "No users configured yet. Press [a] to create the first REST API user.",
            )
            .style(Style::default().fg(Color::Yellow))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Registered REST API Users"),
            )
            .wrap(Wrap { trim: true });
            frame.render_widget(empty, chunks[1]);
        } else {
            let items: Vec<ListItem> = self
                .users
                .iter()
                .map(|u| ListItem::new(format!("  {u}")))
                .collect();
            let list = List::new(items)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title("Registered REST API Users (Up/Down or j/k to select)"),
                )
                .highlight_style(
                    Style::default()
                        .bg(Color::Cyan)
                        .fg(Color::Black)
                        .add_modifier(Modifier::BOLD),
                )
                .highlight_symbol("> ");
            frame.render_stateful_widget(list, chunks[1], &mut self.list_state);
        }

        // Status bar
        let status_color = match self.status_level {
            StatusLevel::Info => Color::White,
            StatusLevel::Success => Color::Green,
            StatusLevel::Error => Color::Red,
        };
        let status = Paragraph::new(self.status_message.as_str())
            .style(Style::default().fg(status_color))
            .block(Block::default().borders(Borders::ALL).title("Status"));
        frame.render_widget(status, chunks[2]);

        // Shortcut footer
        let footer = Paragraph::new(
            " [a] Add User  |  [p] Change Password  |  [v] Verify Password  |  [d] Delete User  |  [r] Refresh  |  [q] Quit",
        )
        .style(Style::default().fg(Color::Gray))
        .block(Block::default().borders(Borders::ALL).title("Controls"));
        frame.render_widget(footer, chunks[3]);

        // Modal overlays
        match &self.mode {
            InputMode::Normal => {}
            InputMode::AddUser {
                username,
                password,
                confirm,
                active_field,
            } => {
                let area = centered_rect(64, 12, frame.area());
                frame.render_widget(Clear, area);
                let lines = vec![
                    field_line("Username:         ", username, false, *active_field == 0),
                    field_line("Password:         ", password, true, *active_field == 1),
                    field_line("Confirm Password: ", confirm, true, *active_field == 2),
                    Line::from(""),
                    Line::from(Span::styled(
                        "Tab/Arrows: switch field | Enter: next/submit | Esc: cancel",
                        Style::default().fg(Color::Gray),
                    )),
                ];
                let modal = Paragraph::new(lines)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(Color::Cyan))
                            .title("Add New User"),
                    )
                    .wrap(Wrap { trim: false });
                frame.render_widget(modal, area);
            }
            InputMode::ChangePassword {
                username,
                password,
                confirm,
                active_field,
            } => {
                let area = centered_rect(64, 11, frame.area());
                frame.render_widget(Clear, area);
                let lines = vec![
                    Line::from(format!("User: {username}")),
                    Line::from(""),
                    field_line("New Password:     ", password, true, *active_field == 0),
                    field_line("Confirm Password: ", confirm, true, *active_field == 1),
                    Line::from(""),
                    Line::from(Span::styled(
                        "Tab/Arrows: switch field | Enter: next/save | Esc: cancel",
                        Style::default().fg(Color::Gray),
                    )),
                ];
                let modal = Paragraph::new(lines)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(Color::Yellow))
                            .title("Change Password"),
                    )
                    .wrap(Wrap { trim: false });
                frame.render_widget(modal, area);
            }
            InputMode::VerifyPassword { username, password } => {
                let area = centered_rect(64, 9, frame.area());
                frame.render_widget(Clear, area);
                let lines = vec![
                    Line::from(format!("User: {username}")),
                    Line::from(""),
                    field_line("Password: ", password, true, true),
                    Line::from(""),
                    Line::from(Span::styled(
                        "Enter: verify | Esc: cancel",
                        Style::default().fg(Color::Gray),
                    )),
                ];
                let modal = Paragraph::new(lines)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(Color::Green))
                            .title("Verify Credentials"),
                    )
                    .wrap(Wrap { trim: false });
                frame.render_widget(modal, area);
            }
            InputMode::ConfirmDelete { username } => {
                let area = centered_rect(56, 7, frame.area());
                frame.render_widget(Clear, area);
                let lines = vec![
                    Line::from(format!(
                        "Permanently delete user '{username}' from MariaDB?"
                    )),
                    Line::from(""),
                    Line::from(Span::styled(
                        "[y] Confirm Delete   |   [n / Esc] Cancel",
                        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                    )),
                ];
                let modal = Paragraph::new(lines)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(Color::Red))
                            .title("Confirm Deletion"),
                    )
                    .wrap(Wrap { trim: true });
                frame.render_widget(modal, area);
            }
        }
    }
}

fn field_line(label: &str, value: &str, masked: bool, focused: bool) -> Line<'static> {
    let displayed = if masked {
        "*".repeat(value.chars().count())
    } else {
        value.to_string()
    };
    let cursor = if focused { "_" } else { "" };
    let style = if focused {
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    Line::from(vec![
        Span::styled(label.to_string(), style),
        Span::styled(format!("{displayed}{cursor}"), style),
    ])
}

fn centered_rect(percent_x: u16, height: u16, area: Rect) -> Rect {
    let clamped_height = height.min(area.height.saturating_sub(2)).max(3);
    let top_pad = area.height.saturating_sub(clamped_height) / 2;
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(top_pad),
            Constraint::Length(clamped_height),
            Constraint::Min(0),
        ])
        .split(area);

    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1]);
    horizontal[1]
}

#[cfg_attr(coverage_nightly, coverage(off))]
fn run_tui<S: UserStore>(store: S, db_label: String) -> Result<(), String> {
    let mut app = TuiApp::new(store, db_label).map_err(|e| e.to_string())?;

    enable_raw_mode().map_err(|e| format!("Failed to enable terminal raw mode: {e}"))?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)
        .map_err(|e| format!("Failed to enter alternate screen: {e}"))?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal =
        Terminal::new(backend).map_err(|e| format!("Failed to initialize terminal: {e}"))?;

    let loop_result: Result<(), String> = (|| {
        while !app.should_quit {
            terminal
                .draw(|frame| app.render(frame))
                .map_err(|e| format!("Terminal draw error: {e}"))?;
            if let Event::Key(key) = event::read().map_err(|e| format!("Input read error: {e}"))? {
                app.handle_key(key);
            }
        }
        Ok(())
    })();

    let _ = disable_raw_mode();
    let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen);
    let _ = terminal.show_cursor();

    loop_result
}

#[cfg_attr(coverage_nightly, coverage(off))]
fn main() -> ExitCode {
    let cli = Cli::parse();

    let config = match load_config(&cli.config) {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("Error: {err}");
            return ExitCode::FAILURE;
        }
    };

    let db_label = format!(
        "{}@{}:{}/{}",
        config.sql_interface.db_user,
        config.sql_interface.db_host,
        config.sql_interface.db_port,
        config.sql_interface.db_name
    );

    let mut store = match SqlInterfaceUsers::connect(&config.sql_interface) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("Error connecting to MariaDB ({db_label}): {err}");
            return ExitCode::FAILURE;
        }
    };

    match cli.command {
        None | Some(Commands::Tui) => match run_tui(store, db_label) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("Error: {err}");
                ExitCode::FAILURE
            }
        },
        Some(cmd) => {
            let stdin = io::stdin();
            let mut stdin_lock = stdin.lock();
            let stdout = io::stdout();
            let mut stdout_lock = stdout.lock();
            match execute_cli_command(cmd, &mut store, &mut stdin_lock, &mut stdout_lock) {
                Ok(true) => ExitCode::SUCCESS,
                Ok(false) => ExitCode::FAILURE,
                Err(err) => {
                    eprintln!("Error: {err}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aquarium_control::database::sql_interface_users::{
        hash_password, validate_username, verify_password_hash,
    };
    use ratatui::backend::TestBackend;
    use std::collections::BTreeMap;
    use std::io::Cursor;

    #[derive(Default)]
    struct InMemoryUserStore {
        users: BTreeMap<String, String>,
    }

    impl UserStore for InMemoryUserStore {
        fn list_users(&mut self) -> Result<Vec<String>, UserManagementError> {
            Ok(self.users.keys().cloned().collect())
        }

        fn user_exists(&mut self, username: &str) -> Result<bool, UserManagementError> {
            Ok(self.users.contains_key(username))
        }

        fn create_user(
            &mut self,
            username: &str,
            password: &str,
        ) -> Result<(), UserManagementError> {
            let valid = validate_username(username)?;
            if self.users.contains_key(&valid) {
                return Err(UserManagementError::UserAlreadyExists(valid));
            }
            let hashed = hash_password(password)?;
            self.users.insert(valid, hashed);
            Ok(())
        }

        fn update_password(
            &mut self,
            username: &str,
            new_password: &str,
        ) -> Result<(), UserManagementError> {
            let valid = validate_username(username)?;
            if !self.users.contains_key(&valid) {
                return Err(UserManagementError::UserNotFound(valid));
            }
            let hashed = hash_password(new_password)?;
            self.users.insert(valid, hashed);
            Ok(())
        }

        fn delete_user(&mut self, username: &str) -> Result<(), UserManagementError> {
            let valid = validate_username(username)?;
            if self.users.remove(&valid).is_none() {
                return Err(UserManagementError::UserNotFound(valid));
            }
            Ok(())
        }

        fn verify_user(
            &mut self,
            username: &str,
            password: &str,
        ) -> Result<bool, UserManagementError> {
            let valid = validate_username(username)?;
            let hash = self
                .users
                .get(&valid)
                .ok_or_else(|| UserManagementError::UserNotFound(valid))?;
            verify_password_hash(password, hash)
        }
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn type_text<S: UserStore>(app: &mut TuiApp<S>, text: &str) {
        for c in text.chars() {
            app.handle_key(key(KeyCode::Char(c)));
        }
    }

    #[test]
    // Verifies clap CLI argument parsing for default TUI launch, explicit subcommands, global --config flag, and stdin/yes flags.
    // [utest->SW_REQ__tools__user_management_cli_tui]
    fn test_cli_argument_parsing() {
        let default_tui = Cli::try_parse_from(["aquarium_users"]).unwrap();
        assert_eq!(default_tui.config, DEFAULT_CONFIG_PATH);
        assert_eq!(default_tui.command, None);

        let add_cmd = Cli::try_parse_from([
            "aquarium_users",
            "--config",
            "custom.toml",
            "add",
            "alice",
            "--password-stdin",
        ])
        .unwrap();
        assert_eq!(add_cmd.config, "custom.toml");
        assert_eq!(
            add_cmd.command,
            Some(Commands::Add {
                username: "alice".to_string(),
                password_stdin: true,
            })
        );

        let del_cmd = Cli::try_parse_from(["aquarium_users", "delete", "alice", "--yes"]).unwrap();
        assert_eq!(
            del_cmd.command,
            Some(Commands::Delete {
                username: "alice".to_string(),
                yes: true,
            })
        );
    }

    #[test]
    // Verifies CLI subcommands (list, add, passwd, verify, delete) execute end-to-end against UserStore with stdin passwords and confirmation prompts.
    // [utest->SW_REQ__tools__user_management_cli_tui]
    fn test_cli_subcommand_lifecycle() {
        let mut store = InMemoryUserStore::default();
        let mut out = Vec::new();
        let mut empty_in = Cursor::new(Vec::<u8>::new());

        // List empty
        assert!(execute_cli_command(Commands::List, &mut store, &mut empty_in, &mut out).unwrap());
        assert!(String::from_utf8(out.clone()).unwrap().contains("no users"));

        // Add user via stdin
        out.clear();
        let mut pass_in = Cursor::new(b"secret1\n".to_vec());
        assert!(execute_cli_command(
            Commands::Add {
                username: "alice".into(),
                password_stdin: true,
            },
            &mut store,
            &mut pass_in,
            &mut out,
        )
        .unwrap());

        // List shows alice
        out.clear();
        assert!(execute_cli_command(Commands::List, &mut store, &mut empty_in, &mut out).unwrap());
        assert_eq!(String::from_utf8(out.clone()).unwrap().trim(), "alice");

        // Verify valid & invalid password
        out.clear();
        let mut good_in = Cursor::new(b"secret1\n".to_vec());
        assert!(execute_cli_command(
            Commands::Verify {
                username: "alice".into(),
                password_stdin: true,
            },
            &mut store,
            &mut good_in,
            &mut out,
        )
        .unwrap());

        out.clear();
        let mut bad_in = Cursor::new(b"wrong\n".to_vec());
        assert!(!execute_cli_command(
            Commands::Verify {
                username: "alice".into(),
                password_stdin: true,
            },
            &mut store,
            &mut bad_in,
            &mut out,
        )
        .unwrap());

        // Update password
        out.clear();
        let mut new_pass_in = Cursor::new(b"secret2\n".to_vec());
        assert!(execute_cli_command(
            Commands::Passwd {
                username: "alice".into(),
                password_stdin: true,
            },
            &mut store,
            &mut new_pass_in,
            &mut out,
        )
        .unwrap());
        assert!(store.verify_user("alice", "secret2").unwrap());

        // Delete declined via prompt returns false and preserves user
        out.clear();
        let mut no_in = Cursor::new(b"n\n".to_vec());
        assert!(!execute_cli_command(
            Commands::Delete {
                username: "alice".into(),
                yes: false,
            },
            &mut store,
            &mut no_in,
            &mut out,
        )
        .unwrap());
        assert!(store.user_exists("alice").unwrap());

        // Delete with --yes removes user
        out.clear();
        assert!(execute_cli_command(
            Commands::Delete {
                username: "alice".into(),
                yes: true,
            },
            &mut store,
            &mut empty_in,
            &mut out,
        )
        .unwrap());
        assert!(!store.user_exists("alice").unwrap());
    }

    #[test]
    // Verifies interactive TUI state transitions (add user, change password, verify password, delete confirmation, and quit) and headless ratatui rendering.
    // [utest->SW_REQ__tools__user_management_cli_tui]
    fn test_tui_workflows_and_rendering() {
        let store = InMemoryUserStore::default();
        let mut app = TuiApp::new(store, "aquarium@127.0.0.1:3306/aquarium".into()).unwrap();
        let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();

        // Render initial empty state
        terminal.draw(|f| app.render(f)).unwrap();
        assert!(app.users.is_empty());

        // Add user via modal
        app.handle_key(key(KeyCode::Char('a')));
        type_text(&mut app, "bob");
        app.handle_key(key(KeyCode::Enter));
        type_text(&mut app, "pass1");
        app.handle_key(key(KeyCode::Enter));
        type_text(&mut app, "pass1");
        terminal.draw(|f| app.render(f)).unwrap();
        app.handle_key(key(KeyCode::Enter));
        assert_eq!(app.users, vec!["bob".to_string()]);
        assert_eq!(app.status_level, StatusLevel::Success);

        // Change password via modal
        app.handle_key(key(KeyCode::Char('p')));
        type_text(&mut app, "pass2");
        app.handle_key(key(KeyCode::Tab));
        type_text(&mut app, "pass2");
        terminal.draw(|f| app.render(f)).unwrap();
        app.handle_key(key(KeyCode::Enter));
        assert_eq!(app.status_level, StatusLevel::Success);

        // Verify updated password via modal
        app.handle_key(key(KeyCode::Char('v')));
        type_text(&mut app, "pass2");
        terminal.draw(|f| app.render(f)).unwrap();
        app.handle_key(key(KeyCode::Enter));
        assert_eq!(app.status_level, StatusLevel::Success);
        assert!(app.status_message.contains("valid"));

        // Delete user via confirmation modal
        app.handle_key(key(KeyCode::Char('d')));
        terminal.draw(|f| app.render(f)).unwrap();
        app.handle_key(key(KeyCode::Char('y')));
        assert!(app.users.is_empty());
        assert_eq!(app.status_level, StatusLevel::Success);

        // Quit cleanly
        app.handle_key(key(KeyCode::Char('q')));
        assert!(app.should_quit);
    }
}
