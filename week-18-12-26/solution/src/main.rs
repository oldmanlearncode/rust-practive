use rust_week_18_12_26::*;

fn assert_vm(p: &ResourcePlan, name: &str, cpu: u32, ram: u32) {
    let vm=match p.vm(name) { Some(vm)=>vm, None=>panic!("Thiếu VM") };
    assert_eq!(vm.cpu(),cpu);
    assert_eq!(vm.ram(),ram);
}
fn main() {
    assert_eq!(shortfall(3,5),Some(2));
    assert_eq!(shortfall(3,3),None);
    assert_eq!(shortfall(5,3),None);
    assert_eq!(shortfall(0,0),None);
    assert_eq!(shortfall(0,u32::MAX),Some(u32::MAX));
    assert_eq!(shortfall(u32::MAX,0),None);
    assert_eq!(shortfall(u32::MAX,u32::MAX),None);
    assert!(validate_request(1,24).is_ok());
    assert!(validate_request(4,1).is_ok());
    assert!(matches!(validate_request(0,0),Err(PlanError::InvalidCpu)));
    for invalid in [0,5,u32::MAX] {
        assert!(matches!(validate_request(invalid,1),Err(PlanError::InvalidCpu)));
    }
    for invalid in [0,25,u32::MAX] {
        assert!(matches!(validate_request(1,invalid),Err(PlanError::InvalidRam)));
    }
    match split_owned(vec!["A".into(),"Ảnh🦀".into(),"B".into()],1) {
        Ok((a,b))=> { assert_eq!(a,vec!["A".to_string()]); assert_eq!(b,vec!["Ảnh🦀".to_string(),"B".to_string()]); }
        Err(_)=>panic!("Index hợp lệ"),
    }
    assert_eq!(split_owned(vec![],0),Ok((vec![],vec![])));
    assert_eq!(split_owned(vec!["".into(),"A".into(),"A".into()],0),
        Ok((vec![],vec!["".to_string(),"A".to_string(),"A".to_string()])));
    assert_eq!(split_owned(vec![" A ".into()],1),Ok((vec![" A ".to_string()],vec![])));
    assert_eq!(split_owned(vec![],usize::MAX),Err("out_of_range".to_string()));

    assert!(matches!(ResourcePlan::new(0,0),Err(PlanError::InvalidCpu)));
    assert!(matches!(ResourcePlan::new(1,25),Err(PlanError::InvalidRam)));
    let mut p=match ResourcePlan::new(4,24) {Ok(p)=>p,Err(_)=>panic!("Plan hợp lệ")};
    assert_eq!(p.limits(),(4,24));
    assert_eq!(p.available(),(4,24));
    assert_eq!(p.len(),0);
    assert!(p.vm("Ảnh🦀").is_none());
    assert!(p.remove("missing").is_none());
    assert!(p.ram_by_cpu().is_empty());
    assert!(matches!(p.allocate(" \n".into(),0,0),Err(PlanError::BlankName)));
    assert!(matches!(p.allocate("bad".into(),0,0),Err(PlanError::InvalidCpu)));
    assert!(matches!(p.allocate("bad".into(),1,u32::MAX),Err(PlanError::InvalidRam)));
    assert_eq!(p.available(),(4,24));
    assert_eq!(p.len(),0);
    assert!(p.allocate("Ảnh🦀".into(),2,16).is_ok());
    assert!(matches!(p.allocate("Ảnh🦀".into(),0,1),Err(PlanError::InvalidCpu)));
    assert!(matches!(p.allocate("Ảnh🦀".into(),4,24),Err(PlanError::Duplicate)));
    assert!(matches!(p.allocate("large".into(),3,24),Err(PlanError::CpuShortfall {missing:1})));
    assert!(matches!(p.allocate("Wiki".into(),1,9),Err(PlanError::RamShortfall {missing:1})));
    assert_eq!(p.available(),(2,8));
    assert_eq!(p.len(),1);
    assert!(p.vm("large").is_none());
    assert!(p.vm("Wiki").is_none());
    assert_vm(&p,"Ảnh🦀",2,16);
    let report=p.ram_by_cpu();
    assert_eq!(report.len(),1);
    assert_eq!(report.get(&2),Some(&16));
    assert!(p.allocate("Wiki".into(),1,8).is_ok());
    assert_eq!(p.available(),(1,0));
    assert_vm(&p,"Wiki",1,8);
    assert!(matches!(p.allocate("Z".into(),1,1),Err(PlanError::RamShortfall {missing:1})));
    assert_eq!(p.len(),2);
    assert_eq!(p.available(),(1,0));
    assert_eq!(p.limits(),(4,24));
    assert_vm(&p,"Ảnh🦀",2,16);
    assert_vm(&p,"Wiki",1,8);
    assert!(p.remove("missing").is_none());
    assert_eq!(p.available(),(1,0));
    let removed=match p.remove("Ảnh🦀") {Some(vm)=>vm,None=>panic!("Phải xóa được")};
    assert_eq!((removed.cpu(),removed.ram()),(2,16));
    assert!(p.vm("Ảnh🦀").is_none());
    assert_eq!(p.available(),(3,16));
    assert!(p.allocate(" A ".into(),1,4).is_ok());
    assert!(p.allocate("A".into(),1,4).is_ok());
    assert_vm(&p," A ",1,4);
    assert_vm(&p,"A",1,4);
    assert_eq!(p.available(),(1,8));
    let now=p.ram_by_cpu();
    assert_eq!(now.len(),1);
    assert_eq!(now.get(&1),Some(&16));
    assert_eq!(report.get(&2),Some(&16)); // Báo cáo cũ vẫn độc lập.
    assert!(p.remove("A").is_some());
    assert!(p.remove(" A ").is_some());
    assert!(p.remove("Wiki").is_some());
    assert_eq!(p.len(),0);
    assert_eq!(p.available(),(4,24));
    assert!(p.ram_by_cpu().is_empty());
    assert!(p.allocate("full".into(),4,24).is_ok());
    assert_eq!(p.available(),(0,0));
    assert!(matches!(p.allocate("both".into(),1,1),Err(PlanError::CpuShortfall {missing:1})));
    assert_eq!(p.len(),1);
    assert_vm(&p,"full",4,24);
    println!("Tất cả case đã pass — có thể nộp review.");
}
