pub enum PlanError {
    BlankName,
    InvalidCpu,
    InvalidRam,
    Duplicate,
    CpuShortfall { missing: u32 },
    RamShortfall { missing: u32 },
}
pub fn shortfall(available: u32, requested: u32) -> Option<u32> {
    todo!("Bài 1")
}
pub fn validate_request(cpu: u32, ram: u32) -> Result<(), PlanError> {
    todo!("Bài 2")
}
pub fn split_owned(names: Vec<String>, at: usize) -> Result<(Vec<String>, Vec<String>), String> {
    todo!("Bài 3")
}
