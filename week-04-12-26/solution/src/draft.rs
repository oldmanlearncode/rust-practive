use crate::LengthChange;
use std::collections::HashMap;

pub enum EditError {
    TooLong,
    HistoryFull,
    NoHistory,
}
pub struct Draft {
    current: String,
    history: Vec<String>,
}
impl Draft {
    pub fn new() -> Self { todo!() }
    pub fn text(&self) -> &str { todo!() }
    pub fn history(&self) -> &[String] { todo!() }
    pub fn change_to(&mut self, new_text: String) -> Result<bool, EditError> { todo!() }
    pub fn undo(&mut self) -> Result<(), EditError> { todo!() }
    pub fn preview_change(&self, text: &str) -> LengthChange { todo!() }
    pub fn history_lengths(&self) -> HashMap<usize, usize> { todo!() }
}
