// Jackson Coxson

mod arg_types;
mod collect;

use std::collections::HashMap;

pub use arg_types::*;
pub use collect::*;
use owo_colors::OwoColorize;

#[derive(Debug, Default)]
pub struct JkCommand {
    flags: Vec<JkFlag>,
    subcommands: HashMap<String, JkCommand>,
    arguments: Vec<JkArgument>,
    help: String,
    subcommand_required: bool,
}

#[derive(Debug)]
pub struct JkFlag {
    long: String,
    short: Option<String>,
    kind: Option<JkArgument>,
    required: bool,
    help: String,
    short_circuit: Option<fn()>,
}

#[derive(Debug)]
pub struct JkArgument {
    kind: ArgKind,
    required: bool,
    help: String,
}

#[derive(Debug)]
pub enum ArgKind {
    Choice(Vec<String>),
    Literal,
}

impl JkCommand {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn help(mut self, msg: &str) -> Self {
        self.help = msg.to_string();
        self
    }

    pub fn with_flag(mut self, flag: JkFlag) -> Self {
        self.flags.push(flag);
        self
    }

    pub fn add_flag(&mut self, flag: JkFlag) {
        self.flags.push(flag);
    }

    pub fn with_subcommand(mut self, name: &str, command: JkCommand) -> Self {
        self.subcommands.insert(name.to_string(), command);
        self
    }

    pub fn add_subcommand(&mut self, name: &str, command: JkCommand) {
        self.subcommands.insert(name.to_string(), command);
    }

    pub fn subcommand_required(mut self, required: bool) -> Self {
        self.subcommand_required = required;
        self
    }

    pub fn set_subcommand_required(&mut self, required: bool) {
        self.subcommand_required = required;
    }

    pub fn with_argument(mut self, argument: JkArgument) -> Self {
        self.arguments.push(argument);
        self
    }

    pub fn add_argument(&mut self, argument: JkArgument) {
        self.arguments.push(argument);
    }

    pub fn print_help(&self) {
        self.internal_print(0);
    }

    fn internal_print(&self, indent: usize) {
        let pad = " ".repeat(indent);
        eprintln!("{pad}{}", self.help);

        if !self.flags.is_empty() {
            eprintln!("\n{pad}Flags:");
            for f in &self.flags {
                f.internal_print(indent + 2);
            }
        }

        if !self.subcommands.is_empty() {
            eprintln!(
                "\n{pad}Subcommands{}:",
                if self.subcommand_required {
                    " (required)"
                } else {
                    ""
                }
                .red()
            );

            let mut subs = self.subcommands.keys().collect::<Vec<&String>>();
            subs.sort_unstable();
            for name in subs {
                let s = self.subcommands.get(name).unwrap();
                eprintln!("{pad}  {name}");
                s.internal_print(indent + 4);
            }
        }

        if !self.arguments.is_empty() {
            eprintln!("\n{pad}Arguments:");
            for a in &self.arguments {
                a.internal_print(indent + 2);
            }
        }
        eprintln!();
    }
}

impl JkFlag {
    pub fn new(name: &str) -> Self {
        Self {
            long: name.to_string(),
            short: None,
            kind: None,
            required: false,
            help: "".to_string(),
            short_circuit: None,
        }
    }

    pub fn with_help(mut self, help: &str) -> Self {
        self.help = help.to_string();
        self
    }

    pub fn set_help(&mut self, help: &str) {
        self.help = help.to_string();
    }

    pub fn with_short(mut self, short: &str) -> Self {
        self.short = Some(short.to_string());
        self
    }

    pub fn set_short(&mut self, short: &str) {
        self.short = Some(short.to_string());
    }

    pub fn with_argument(mut self, argument: JkArgument) -> Self {
        self.kind = Some(argument);
        self
    }

    pub fn set_argument(&mut self, argument: JkArgument) {
        self.kind = Some(argument);
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn with_short_circuit(mut self, execute: fn()) -> Self {
        self.short_circuit = Some(execute);
        self
    }

    fn internal_print(&self, indent: usize) {
        let pad = " ".repeat(indent);
        eprintln!(
            "{pad} --{}{} {}{}    {}",
            self.long,
            match &self.short {
                Some(s) => format!(" -{s}"),
                None => "".to_string(),
            },
            if let Some(kind) = &self.kind {
                kind.stringify_expected_input()
            } else {
                "".to_string()
            }
            .bright_blue(),
            if self.required { " (required)" } else { "" }.red(),
            self.help
        );
    }
}

impl JkArgument {
    pub fn new() -> Self {
        Self {
            kind: ArgKind::Literal,
            required: false,
            help: "".to_string(),
        }
    }

    pub fn new_choices(choices: &[&str]) -> Self {
        Self {
            kind: ArgKind::Choice(choices.iter().map(|x| x.to_string()).collect()),
            required: false,
            help: "".to_string(),
        }
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn with_help(mut self, help: &str) -> Self {
        self.help = help.to_string();
        self
    }

    pub fn set_help(&mut self, help: &str) {
        self.help = help.to_string();
    }

    fn stringify_expected_input(&self) -> String {
        if let ArgKind::Choice(items) = &self.kind {
            let mut s = "{".to_string();
            for i in items {
                s.push_str(i);
                s.push('|');
            }
            s.push('}');
            s
        } else {
            "<value>".to_string()
        }
    }

    fn internal_print(&self, indent: usize) {
        let pad = " ".repeat(indent);
        eprintln!(
            "{pad}{}{}{}{}",
            if self.required { "(required) " } else { "" },
            self.stringify_expected_input(),
            if self.help.is_empty() { "" } else { " - " },
            self.help
        );
    }
}

impl Default for JkArgument {
    fn default() -> Self {
        Self::new()
    }
}
