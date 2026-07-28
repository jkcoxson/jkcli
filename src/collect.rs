// Jackson Coxson

use std::{
    collections::{HashMap, VecDeque},
    env::Args,
};

use dialoguer::theme::ColorfulTheme;
use owo_colors::OwoColorize;

use crate::{ArgKind, JkArgumentType, JkCommand};

#[derive(Clone, Debug)]
pub struct CollectedArguments {
    flags: HashMap<String, String>,
    subcommands: HashMap<String, Self>,
    arguments: VecDeque<String>,
}

fn print_help_hint() {
    eprintln!("{}", "Use --help to see how to use this".dimmed());
}

impl JkCommand {
    pub fn collect(&self) -> Option<CollectedArguments> {
        let mut args = std::env::args();
        let _ = args.next(); // bin name

        self.collect_internal(&mut args)
    }

    fn collect_internal(&self, args: &mut Args) -> Option<CollectedArguments> {
        // Check argument requirement validity
        let mut required_trip = false;
        for a in &self.arguments {
            if !a.required {
                required_trip = true;
            } else if required_trip {
                panic!("[jkcli] A required argument was set after non-required arguments!");
            }
        }

        let mut flags = HashMap::new();
        let mut subcommands = HashMap::new();
        let mut arguments = VecDeque::new();
        let mut hint_printed = false;

        let mut arg_index = 0;

        while let Some(arg) = args.next() {
            // Check if it's a flag.
            // A token starting with '-' followed by a digit or '.' is a negative number,
            // not a flag (e.g. "-122.5" should be treated as a positional argument).
            let is_negative_number = arg.starts_with('-')
                && arg.len() > 1
                && arg
                    .chars()
                    .nth(1)
                    .is_some_and(|c| c.is_ascii_digit() || c == '.');
            if arg.starts_with('-') && !is_negative_number {
                let mut found_flag = None;
                if arg.starts_with("--") {
                    // looking for a long
                    if arg.len() == 2 {
                        continue;
                    }
                    let arg = arg.strip_prefix("--").unwrap();
                    for f in &self.flags {
                        if f.long == arg {
                            found_flag = Some(f);
                            break;
                        }
                    }
                } else {
                    if arg.len() == 1 {
                        continue;
                    }
                    let arg = arg.strip_prefix('-').unwrap();
                    for f in &self.flags {
                        if let Some(short) = &f.short
                            && short == arg
                        {
                            found_flag = Some(f);
                            break;
                        }
                    }
                }

                match found_flag {
                    Some(found_flag) => {
                        if let Some(execute) = found_flag.short_circuit {
                            execute();
                        }

                        // slurp the next argument
                        let flag_value = match &found_flag.kind {
                            Some(arg) => {
                                match args.next() {
                                    Some(v) => v,
                                    None => {
                                        // ask the user for input
                                        if arg.required {
                                            if !hint_printed {
                                                print_help_hint();
                                                hint_printed = true;
                                            }
                                            match &arg.kind {
                                                ArgKind::Choice(items) => {
                                                    let d = dialoguer::Select::with_theme(
                                                        &ColorfulTheme::default(),
                                                    )
                                                    .with_prompt(format!(
                                                        "Missing value for {} - {}",
                                                        found_flag.long, found_flag.help
                                                    ))
                                                    .items(items)
                                                    .default(0)
                                                    .interact();
                                                    let d = d.ok()?;
                                                    items[d].to_string()
                                                }
                                                ArgKind::Literal => {
                                                    let d = dialoguer::Input::with_theme(
                                                        &ColorfulTheme::default(),
                                                    )
                                                    .with_prompt(format!(
                                                        "Missing value for {} - {}",
                                                        found_flag.long, found_flag.help
                                                    ))
                                                    .interact();
                                                    d.ok()?
                                                }
                                            }
                                        } else {
                                            "".to_string()
                                        }
                                    }
                                }
                            }
                            None => "".to_string(),
                        };
                        flags.insert(found_flag.long.clone(), flag_value);
                    }
                    None => {
                        eprintln!("{}", format!("Unknown flag {arg}").yellow());
                    }
                }
                continue;
            }

            // check if it's a subcommand
            let mut resolved = false;
            for (sub_name, command) in &self.subcommands {
                if sub_name == &arg {
                    subcommands.insert(sub_name.to_string(), command.collect_internal(args)?);
                    resolved = true;
                }
            }
            if resolved {
                continue;
            }

            // must be an argument
            if let Some(a) = self.arguments.get(arg_index) {
                match &a.kind {
                    ArgKind::Choice(items) => {
                        if items.contains(&arg) {
                            arguments.push_back(arg);
                        } else {
                            eprintln!("{} - options are: {:#?}", "Invalid argument".red(), items);
                            return None;
                        }
                    }
                    ArgKind::Literal => {
                        arguments.push_back(arg);
                    }
                }
                arg_index += 1;
            } else {
                eprintln!("{}", format!("Ignoring invalid argument `{arg}`").yellow());
            }
        }

        // make sure we've collected everything we needed
        for a in &self.arguments[arg_index..] {
            if a.required {
                if !hint_printed {
                    print_help_hint();
                    hint_printed = true;
                }
                let value = match &a.kind {
                    ArgKind::Choice(items) => {
                        let d = dialoguer::Select::with_theme(&ColorfulTheme::default())
                            .with_prompt(format!("Missing argument - {}", a.help))
                            .items(items)
                            .default(0)
                            .interact();
                        let d = d.ok()?;
                        items[d].to_string()
                    }
                    ArgKind::Literal => {
                        let d = dialoguer::Input::with_theme(&ColorfulTheme::default())
                            .with_prompt(format!("Missing argument - {}", a.help))
                            .interact();
                        d.ok()?
                    }
                };
                arguments.push_back(value);
            }
        }

        for f in &self.flags {
            if f.required
                && let Some(flag_kind) = &f.kind
                && !flags.contains_key(&f.long)
            {
                if !flag_kind.required {
                    continue;
                }

                if !hint_printed {
                    print_help_hint();
                    hint_printed = true;
                }

                let value = match &flag_kind.kind {
                    ArgKind::Choice(items) => {
                        let d = dialoguer::Select::with_theme(&ColorfulTheme::default())
                            .with_prompt(format!("Missing flag {} - {}", f.long, f.help))
                            .items(items)
                            .default(0)
                            .interact();
                        let d = d.ok()?;
                        items[d].to_string()
                    }
                    ArgKind::Literal => {
                        let d = dialoguer::Input::with_theme(&ColorfulTheme::default())
                            .with_prompt(format!("Missing flag {} - {}", f.long, f.help))
                            .interact();
                        d.ok()?
                    }
                };
                arguments.push_back(value);
            }
        }

        if self.subcommand_required && subcommands.is_empty() {
            if !hint_printed {
                print_help_hint();
            }

            let mut items = self.subcommands.keys().collect::<Vec<&String>>();
            items.sort_unstable();
            let d = dialoguer::Select::with_theme(&ColorfulTheme::default())
                .with_prompt("Subcommand required")
                .default(0)
                .items(&items)
                .interact();
            let d = d.ok()?;
            let selected = &items[d].to_string();
            let command = self.subcommands.get(selected).unwrap();
            subcommands.insert(selected.to_string(), command.collect_internal(args)?);
        }

        Some(CollectedArguments {
            flags,
            subcommands,
            arguments,
        })
    }
}

impl CollectedArguments {
    pub fn get_flag<T: JkArgumentType>(&self, name: &str) -> Option<T> {
        let v = self.flags.get(name)?;
        T::parse_arg(v)
    }

    pub fn has_flag(&self, name: &str) -> bool {
        self.flags.contains_key(name)
    }

    pub fn get_subcommand(&self, name: &str) -> Option<&CollectedArguments> {
        self.subcommands.get(name)
    }

    pub fn next_argument<T: JkArgumentType>(&mut self) -> Option<T> {
        let v = self.arguments.pop_front()?;
        T::parse_arg(&v)
    }

    pub fn first_subcommand(&self) -> Option<(&String, &CollectedArguments)> {
        let x = self.subcommands.iter().next()?;
        Some(x)
    }
}
