pub fn run() {
    println!("=== 结构体 ===");

    let user = User {
        name: String::from("Alice"),
        age: 25,
    };

    println!("用户: {}, 年龄: {}", user.name, user.age);
    println!("用户打招呼: {}", user.greet());
}

struct User {
    name: String,
    age: u8,
}

impl User {
    fn greet(&self) -> String {
        format!("你好，我是 {}", self.name)
    }
}
