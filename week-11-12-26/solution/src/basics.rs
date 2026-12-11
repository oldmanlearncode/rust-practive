use std::collections::HashMap;
pub enum PageError {
    InvalidSize,
    OutOfRange,
    BlankName,
}
pub fn page_count(total: usize, size: usize) -> Result<usize, PageError> {
    todo!("Bài 1")
}
pub fn page_at(items: &[String], page: usize, size: usize) -> Result<&[String], PageError> {
    todo!("Bài 2")
}
pub fn group_initials(names: Vec<String>) -> HashMap<char, Vec<String>> {
    todo!("Bài 3")
}
