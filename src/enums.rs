pub fn run() {
    println!("=== 枚举与匹配 ===");

    let msg = Message::Move { x: 10, y: 20 };
    process_message(msg);

    let coin = Coin::Bitcoin(70000.0);
    println!("币种价值: {}", value_in_usd(coin));
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
}

fn process_message(msg: Message) {
    match msg {
        Message::Quit => println!("退出消息"),
        Message::Move { x, y } => println!("移动到 ({}, {})", x, y),
    }
}

enum Coin {
    Bitcoin(f64),
    Ethereum(f64),
}

fn value_in_usd(coin: Coin) -> f64 {
    match coin {
        Coin::Bitcoin(price) => price,
        Coin::Ethereum(price) => price * 0.05,
    }
}
