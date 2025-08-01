use chrono::Local;
// use chrono::Utc;
// this will be the structure that wil handle the errors
#[derive(Debug, Eq, PartialEq)]
pub struct FormError<'a> {
    pub form_values: (&'a str, String),
    pub date: String,
    pub err: &'a str,
}

impl<'a> FormError<'a> {
    pub fn new(field_name: &'a str, field_value: String, err: &'a str) -> Self {
        Self {
            form_values: (field_name, field_value.to_string()),
            date: (Local::now().format("%Y-%m-%d %H:%M:%S").to_string()),
            err: err,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Form {
    pub name: String,
    pub password: String,
}

impl Form {
    pub fn validate(&self) -> Result<(), FormError> {
        if self.name == "" {
            return Err(FormError::new(
                "name",
                self.name.clone(),
                "Username is empty",
            ));
        }
        if self.password.chars().count() < 8 {
            return Err(FormError::new(
                "password",
                self.password.clone(),
                "Password should be at least 8 characters long",
            ));
        } else if self.password.chars().any(|w| w.is_ascii_alphanumeric())
            || self.password.chars().any(|w| !w.is_alphanumeric())
        {
            return Err(FormError::new(
                "password",
                self.password.clone(),
                "Password should be a combination of ASCII numbers, letters and symbols",
            ));
        }
        Ok(())
    }
}
