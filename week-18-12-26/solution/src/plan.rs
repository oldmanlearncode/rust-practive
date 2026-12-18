use crate::PlanError;
use std::collections::HashMap;

pub struct Vm {
    cpu: u32,
    ram: u32,
}
impl Vm {
    pub fn cpu(&self) -> u32 { todo!() }
    pub fn ram(&self) -> u32 { todo!() }
}
pub struct ResourcePlan {
    cpu_limit: u32,
    ram_limit: u32,
    vms: HashMap<String, Vm>,
}
impl ResourcePlan {
    pub fn new(cpu_limit: u32, ram_limit: u32) -> Result<Self, PlanError> { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn limits(&self) -> (u32, u32) { todo!() }
    pub fn available(&self) -> (u32, u32) { todo!() }
    pub fn vm(&self, name: &str) -> Option<&Vm> { todo!() }
    pub fn allocate(&mut self, name: String, cpu: u32, ram: u32) -> Result<(), PlanError> { todo!() }
    pub fn remove(&mut self, name: &str) -> Option<Vm> { todo!() }
    pub fn ram_by_cpu(&self) -> HashMap<u32, u32> { todo!() }
}
