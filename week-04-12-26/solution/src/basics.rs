pub enum LengthChange {
    Equal { len: usize },
    Grew { by: usize },
    Shrank { by: usize },
}
pub fn scalar_len(text: &str) -> usize { todo!("Bài 1") }
pub fn collapse_runs(labels: Vec<String>) -> Vec<String> { todo!("Bài 2") }
pub fn length_change(before: usize, after: usize) -> LengthChange { todo!("Bài 3") }
