pub fn run() {
    println!("=== 模块与作用域 ===");
    my_module::hello();
}

mod my_module {
    pub fn hello() {
        println!("来自子模块的问候！");
    }
}
