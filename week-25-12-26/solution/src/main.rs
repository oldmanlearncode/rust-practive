use rust_week_25_12_26::*;
use std::collections::HashMap;

fn main() {
    assert_eq!(parse_switch(" on\n"),Some(true));
    assert_eq!(parse_switch(" off "),Some(false));
    for bad in ["","ON","true","o n","\u{2003}"] { assert_eq!(parse_switch(bad),None); }
    assert_eq!(count_flips(&[]),0);
    assert_eq!(count_flips(&[true]),0);
    assert_eq!(count_flips(&[false,true,true,false]),2);
    assert_eq!(count_flips(&[true,false,true,false]),3);
    assert_eq!(count_flips(&[false,false,false]),0);
    let mut base=HashMap::new();
    base.insert("A".to_string(),true); base.insert("B".to_string(),false);
    let mut overrides=HashMap::new();
    overrides.insert("A".to_string(),false); overrides.insert("Ảnh🦀".to_string(),true);
    overrides.insert(String::new(),false); overrides.insert(" A ".to_string(),true);
    let merged=merge_overrides(base,overrides);
    assert_eq!(merged.len(),5);
    assert_eq!(merged.get("A"),Some(&false));
    assert_eq!(merged.get("B"),Some(&false));
    assert_eq!(merged.get("Ảnh🦀"),Some(&true));
    assert_eq!(merged.get(""),Some(&false));
    assert_eq!(merged.get(" A "),Some(&true));
    assert!(merge_overrides(HashMap::new(),HashMap::new()).is_empty());
    assert_eq!(merge_overrides(merged.clone(),HashMap::new()),merged);
    assert_eq!(merge_overrides(HashMap::new(),merged.clone()),merged);

    let mut b=SwitchBoard::new();
    assert!(b.states().is_empty()); assert!(b.counts().is_empty());
    assert_eq!(b.state("A"),None);
    assert!(b.apply_batch(&[]).is_ok());
    assert!(matches!(b.register(" \n".into(),true),Err(BoardError::BlankName)));
    assert!(b.states().is_empty());
    assert!(b.register("A".into(),false).is_ok());
    assert!(b.register("B".into(),true).is_ok());
    assert!(b.register("Ảnh🦀".into(),false).is_ok());
    assert!(b.register(" A ".into(),true).is_ok());
    let before=b.states().clone(); // Snapshot harness, không gợi ý clone để rollback.
    assert!(matches!(b.register("A".into(),true),Err(BoardError::Duplicate)));
    assert_eq!(b.states(),&before);
    let input=vec![("A".into(),"on".into()),("B".into(),"invalid".into())];
    let input_before=input.clone();
    assert!(matches!(b.apply_batch(&input),Err(BatchError::InvalidValue {index:1})));
    assert_eq!(input,input_before);
    assert_eq!(b.states(),&before);
    assert!(matches!(b.apply_batch(&[(" ".into(),"invalid".into())]),Err(BatchError::BlankName {index:0})));
    assert!(matches!(b.apply_batch(&[("missing".into(),"invalid".into())]),Err(BatchError::InvalidValue {index:0})));
    assert!(matches!(b.apply_batch(&[("A".into(),"on".into()),("missing".into(),"off".into())]),Err(BatchError::UnknownName {index:1})));
    assert_eq!(b.states(),&before);
    let counts=b.counts();
    assert_eq!(counts.len(),2);
    assert_eq!(counts.get(&true),Some(&2));
    assert_eq!(counts.get(&false),Some(&2));
    assert!(b.apply_batch(&[("A".into(),"on".into()),("A".into()," off ".into()),
        ("Ảnh🦀".into(),"on".into()),(" A ".into(),"off".into())]).is_ok());
    assert_eq!(b.state("A"),Some(false));
    assert_eq!(b.state("B"),Some(true));
    assert_eq!(b.state("Ảnh🦀"),Some(true));
    assert_eq!(b.state(" A "),Some(false));
    assert_eq!(b.state("missing"),None);
    assert_eq!(b.states().len(),4);
    assert_eq!(before.get("Ảnh🦀"),Some(&false));
    let now=b.states().clone();
    assert!(b.apply_batch(&[]).is_ok());
    assert_eq!(b.states(),&now);
    assert!(b.apply_batch(&[("A".into(),"on".into()),(" A ".into(),"on".into())]).is_ok());
    assert_eq!(b.counts().len(),1);
    assert_eq!(b.counts().get(&true),Some(&4));
    assert!(!b.counts().contains_key(&false));
    assert_eq!(counts.get(&false),Some(&2));
    let owned=b.into_states();
    assert_eq!(owned.len(),4);
    for (_,state) in owned { assert!(state); }
    assert!(SwitchBoard::new().into_states().is_empty());
    println!("Tất cả case đã pass — có thể nộp review.");
}
