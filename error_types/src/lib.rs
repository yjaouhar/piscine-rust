use chrono::Local;
// this will be the structure that wil handle the errors
#[derive(Debug, Eq, PartialEq)]
pub struct FormError {
    pub form_values: (String, String),
    pub date: String,
    pub err: String,
}

impl FormError {
    pub fn new(field_name: &'static str, field_value: String, err: &'static str) -> Self {
        Self {
            form_values: (field_name.to_string(), field_value),
            date: (Local::now().format("%Y-%m-%d %H:%M:%S").to_string()),
            err: (err.to_string()),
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

        // || self.password.chars().any(|w| !w.is_ascii_alphanumeric())

        Ok(())
    }
}
