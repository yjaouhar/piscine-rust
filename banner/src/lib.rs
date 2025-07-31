use std::{collections::HashMap, num::ParseFloatError};

#[derive(Debug)]
pub struct Flag {
    short_hand: String,
    long_hand: String,
    desc: String,
}

impl<'a> Flag<'a> {
    pub fn opt_flag(name: &'a str, d: &'a str) -> Self {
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
        self.flags.insert((flag.short_hand.clone(),flag.long_hand.clone()),func)
    }

    pub fn exec_func(&self, input: &str, argv: &[&str]) -> Result<String, String> {
       match self.flags.get(input){
        Some(func) => func(&argv[0] , &argv[1]).map_err(|er| er.to_string()),
        None => Err("Flag not found".to_string()),
       }
    }
}

pub fn div(a: &str, b: &str) -> Result<String, ParseFloatError> {
    let a1 = match a.parse::<f64>()? ;
      let b1 = match b.parse::<f64>()?
  Ok((a1/b1).to_string())
}

pub fn rem(a: &str, b: &str) -> Result<String, ParseFloatError> {
       let a1 = match a.parse::<f64>()?;
      let b1 = match b.parse::<f64>()?;
  Ok((a1%b1).to_string())
}
