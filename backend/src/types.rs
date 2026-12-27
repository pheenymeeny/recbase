use crate::validators::ID_VALIDATOR;

pub struct RecId { value: String }

impl RecId {
    pub fn new(value: &str) -> Result<Self, String> {
        let mut instance = Self {
            value: String::new()
        };

        instance.set(value)?;
        Ok(instance)
    }
    
    pub fn set(&mut self, value: &str) -> Result<(), String> {
        if ID_VALIDATOR.is_match(&value) {
            return Err("Invalid id".into());
        }
        self.value = value.to_string();
        Ok(())
    }

    pub fn get(&self) -> &str {
        &self.value
    }
}