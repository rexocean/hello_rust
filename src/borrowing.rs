pub fn run() {
    println!("=== 借用与引用 ===");

    let s = String::from("rust");
    print_len(&s); // 不夺走所有权
    println!("仍可使用: {}", s);

    let mut s2 = String::from("hello");
    change(&mut s2);
    println!("修改后: {}", s2);
}

fn print_len(s: &String) {
    println!("长度: {}", s.len());
}

fn change(s: &mut String) {
    s.push_str(" world");
}
