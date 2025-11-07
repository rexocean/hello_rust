mod basics;
mod borrowing;
mod enums;
mod modules;
mod ownership;
mod structs;

fn main() {
    println!("Rust 学习系列开始！");

    // 你可以注释/取消注释某行，运行不同章节的示例
    // basics::run();
    ownership::run();
    // borrowing::run();
    // structs::run();
    // enums::run();
    // modules::run();
}
