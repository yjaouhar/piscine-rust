use std::{collections::HashMap, num::ParseFloatError};

#[derive(Debug)]
pub struct Flag {
    short_hand: String,
    long_hand: String,
    desc: String,
}

impl Flag {
    pub fn opt_flag(name: &str, d: &str) -> Self {
        Flag {
            short_hand: format!("-{}", name.chars().nth(0).unwrap().to_string()),
            long_hand: format!("--{}", name),
            desc: d.to_string(),
        }
    }
}

pub type Callback = fn(&str, &str) -> Result<String, ParseFloatError>;

pub struct FlagsHandler {
    pub flags: HashMap<(String, String), Callback>,
}

impl FlagsHandler {
    pub fn add_flag(&mut self, flag: Flag, func: Callback) {
        self.flags.insert(
            (
                flag.short_hand.clone().to_string(),
                flag.long_hand.clone().to_string(),
            ),
            func,
        );
    }

    pub fn exec_func(&self, input: &str, argv: &[&str]) -> Result<String, String> {
        for (k, v) in &self.flags {
            if k.0 == input || k.1 == input {
            
              return v(argv[0] ,argv[1]).map_err(|err| err.to_string());
            }
        }
     Err("error".to_string())
    }
}

pub fn div(a: &str, b: &str) -> Result<String, ParseFloatError> {
    let a1 = a.parse::<f64>()?;
    let b1 = b.parse::<f64>()?;
    Ok((a1 / b1).to_string())
}

pub fn rem(a: &str, b: &str) -> Result<String, ParseFloatError> {
    let a1 = a.parse::<f64>()?;
    let b1 = b.parse::<f64>()?;
    Ok((a1 % b1).to_string())
}
