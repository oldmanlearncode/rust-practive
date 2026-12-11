use crate::PageError;
use std::collections::HashMap;

pub enum ViewState {
    Empty,
    At { page: usize, total_pages: usize },
}
pub struct Album {
    names: Vec<String>,
    page_size: usize,
    active_page: usize,
}
impl Album {
    pub fn new(size: usize) -> Result<Self, PageError> { todo!() }
    pub fn add(&mut self, name: String) -> Result<usize, PageError> { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn size(&self) -> usize { todo!() }
    pub fn state(&self) -> ViewState { todo!() }
    pub fn current(&self) -> &[String] { todo!() }
    pub fn go_to(&mut self, page: usize) -> Result<(), PageError> { todo!() }
    pub fn next(&mut self) -> bool { todo!() }
    pub fn resize(&mut self, size: usize) -> Result<(), PageError> { todo!() }
    pub fn into_groups(self) -> HashMap<char, Vec<String>> { todo!() }
}
