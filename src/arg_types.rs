// Jackson Coxson

use std::path::PathBuf;

pub trait JkArgumentType: Sized {
    fn parse_arg(arg: &str) -> Option<Self>;
    fn print_parse_failure(arg: &str) {
        eprintln!(
            "Failed to parse `{arg}` as `{}`",
            std::any::type_name::<Self>()
        );
    }
}

impl JkArgumentType for u8 {
    fn parse_arg(arg: &str) -> Option<Self> {
        match arg.parse::<Self>().ok() {
            Some(x) => Some(x),
            None => {
                Self::print_parse_failure(arg);
                None
            }
        }
    }
}

impl JkArgumentType for u16 {
    fn parse_arg(arg: &str) -> Option<Self> {
        match arg.parse::<Self>().ok() {
            Some(x) => Some(x),
            None => {
                Self::print_parse_failure(arg);
                None
            }
        }
    }
}

impl JkArgumentType for u32 {
    fn parse_arg(arg: &str) -> Option<Self> {
        match arg.parse::<Self>().ok() {
            Some(x) => Some(x),
            None => {
                Self::print_parse_failure(arg);
                None
            }
        }
    }
}

impl JkArgumentType for u64 {
    fn parse_arg(arg: &str) -> Option<Self> {
        match arg.parse::<Self>().ok() {
            Some(x) => Some(x),
            None => {
                Self::print_parse_failure(arg);
                None
            }
        }
    }
}

impl JkArgumentType for f32 {
    fn parse_arg(arg: &str) -> Option<Self> {
        match arg.parse::<Self>().ok() {
            Some(x) => Some(x),
            None => {
                Self::print_parse_failure(arg);
                None
            }
        }
    }
}

impl JkArgumentType for f64 {
    fn parse_arg(arg: &str) -> Option<Self> {
        match arg.parse::<Self>().ok() {
            Some(x) => Some(x),
            None => {
                Self::print_parse_failure(arg);
                None
            }
        }
    }
}

impl JkArgumentType for String {
    fn parse_arg(arg: &str) -> Option<Self> {
        Some(arg.to_string())
    }
}

impl JkArgumentType for PathBuf {
    fn parse_arg(arg: &str) -> Option<Self> {
        let mut p = PathBuf::new();
        p.push(arg);
        Some(p)
    }
}
