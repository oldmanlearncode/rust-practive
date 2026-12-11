use rust_week_11_12_26::*;

fn main() {
    assert!(matches!(page_count(5,2),Ok(3)));
    assert!(matches!(page_count(4,2),Ok(2)));
    assert!(matches!(page_count(0,2),Ok(0)));
    assert!(matches!(page_count(0,0),Err(PageError::InvalidSize)));
    assert!(matches!(page_count(usize::MAX,1),Ok(usize::MAX)));
    assert!(matches!(page_count(usize::MAX,usize::MAX),Ok(1)));
    let names=vec!["A".to_string(),"B".to_string(),"C".to_string(),"D".to_string(),"🦀".to_string()];
    let before=names.clone(); // Snapshot harness, không cho phép clone trong implementation.
    match page_at(&names,2,2) { Ok(p)=>assert_eq!(p,&names[4..]), Err(_)=>panic!("Trang cuối") }
    match page_at(&names,0,usize::MAX) { Ok(p)=>assert_eq!(p,names.as_slice()), Err(_)=>panic!("Size lớn") }
    assert!(matches!(page_at(&names,usize::MAX,usize::MAX),Err(PageError::OutOfRange)));
    assert!(matches!(page_at(&names,3,2),Err(PageError::OutOfRange)));
    assert!(matches!(page_at(&[],0,1),Err(PageError::OutOfRange)));
    assert!(matches!(page_at(&[],usize::MAX,0),Err(PageError::InvalidSize)));
    assert_eq!(names,before);
    let groups=group_initials(vec!["Ảnh".into(),"A".into(),"Ảnh".into(),"".into()," A".into(),"🦀x".into()]);
    assert_eq!(groups.len(),4);
    assert_eq!(groups.get(&'Ả'),Some(&vec!["Ảnh".to_string(),"Ảnh".to_string()]));
    assert_eq!(groups.get(&'A'),Some(&vec!["A".to_string()]));
    assert_eq!(groups.get(&' '),Some(&vec![" A".to_string()]));
    assert_eq!(groups.get(&'🦀'),Some(&vec!["🦀x".to_string()]));
    assert!(group_initials(vec![]).is_empty());
    assert!(group_initials(vec![String::new()]).is_empty());

    for size in [0,11,usize::MAX] { assert!(matches!(Album::new(size),Err(PageError::InvalidSize))); }
    let mut album=match Album::new(2) { Ok(a)=>a, Err(_)=>panic!("Size hợp lệ") };
    assert_eq!(album.len(),0);
    assert_eq!(album.size(),2);
    assert!(matches!(album.state(),ViewState::Empty));
    assert!(album.current().is_empty());
    assert!(!album.next());
    assert!(matches!(album.go_to(0),Err(PageError::OutOfRange)));
    assert!(matches!(album.add(" \n".into()),Err(PageError::BlankName)));
    assert_eq!(album.len(),0);
    assert!(matches!(album.state(),ViewState::Empty));
    for (i,name) in [(0,"Ảnh"),(1,"B"),(2,"Ảnh"),(3,"D"),(4,"🦀")] {
        assert!(matches!(album.add(name.into()),Ok(n) if n==i));
    }
    assert!(matches!(album.state(),ViewState::At {page:0,total_pages:3}));
    assert_eq!(album.current(),&["Ảnh".to_string(),"B".to_string()]);
    assert!(album.next());
    assert_eq!(album.current(),&["Ảnh".to_string(),"D".to_string()]);
    assert!(album.go_to(2).is_ok());
    assert_eq!(album.current(),&["🦀".to_string()]);
    assert!(!album.next());
    assert!(matches!(album.go_to(usize::MAX),Err(PageError::OutOfRange)));
    assert!(matches!(album.resize(0),Err(PageError::InvalidSize)));
    assert!(matches!(album.resize(11),Err(PageError::InvalidSize)));
    assert!(matches!(album.add(String::new()),Err(PageError::BlankName)));
    assert_eq!(album.len(),5);
    assert_eq!(album.size(),2);
    assert!(matches!(album.state(),ViewState::At {page:2,total_pages:3}));
    assert_eq!(album.current(),&["🦀".to_string()]);
    assert!(matches!(album.add("Z".into()),Ok(5)));
    assert!(matches!(album.state(),ViewState::At {page:2,total_pages:3}));
    assert_eq!(album.current(),&["🦀".to_string(),"Z".to_string()]);
    assert!(album.resize(3).is_ok());
    assert!(matches!(album.state(),ViewState::At {page:0,total_pages:2}));
    assert_eq!(album.current(),&["Ảnh".to_string(),"B".to_string(),"Ảnh".to_string()]);
    assert!(album.next());
    assert_eq!(album.current(),&["D".to_string(),"🦀".to_string(),"Z".to_string()]);
    assert!(album.resize(3).is_ok());
    assert!(matches!(album.state(),ViewState::At {page:0,total_pages:2}));
    assert!(album.resize(10).is_ok());
    assert_eq!(album.current().len(),6);
    assert!(!album.next());
    let groups=album.into_groups();
    assert_eq!(groups.get(&'Ả'),Some(&vec!["Ảnh".to_string(),"Ảnh".to_string()]));
    assert_eq!(groups.len(),5);
    assert_eq!(groups.get(&'Z'),Some(&vec!["Z".to_string()]));
    let mut empty=match Album::new(1) {Ok(a)=>a,Err(_)=>panic!("Size 1")};
    assert!(empty.resize(10).is_ok());
    assert_eq!(empty.size(),10);
    assert!(matches!(empty.state(),ViewState::Empty));
    assert!(empty.into_groups().is_empty());
    println!("Tất cả case đã pass — có thể nộp review.");
}
