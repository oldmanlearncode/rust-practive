use std::collections::HashMap;

pub enum BoardError { BlankName, Duplicate }
pub enum BatchError {
    BlankName { index: usize },
    InvalidValue { index: usize },
    UnknownName { index: usize },
}
pub struct SwitchBoard { states: HashMap<String, bool> }
impl SwitchBoard {
    pub fn new() -> Self { todo!() }
    pub fn register(&mut self, name: String, enabled: bool) -> Result<(), BoardError> { todo!() }
    pub fn state(&self, name: &str) -> Option<bool> { todo!() }
    pub fn states(&self) -> &HashMap<String, bool> { todo!() }
    pub fn apply_batch(&mut self, changes: &[(String, String)]) -> Result<(), BatchError> { todo!() }
    pub fn counts(&self) -> HashMap<bool, usize> { todo!() }
    pub fn into_states(self) -> HashMap<String, bool> { todo!() }
}
