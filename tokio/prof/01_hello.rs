// тааймер
// синхронный код
fn timer_sync(){
    use std::{thread, time};

    let duration = time::Duration::from_secs(1);
    thread::sleep(duration);
    println!("Hello, world!");
}

// ассинхронный таймер
fn timer_async() {
    use std::time;

    let duration = time::Duration::from_secs(1);

    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap()
        .block_on(async {
            tokio::time::sleep(duration).await;
            println!("Hello, world!");
        });
}

// ассинхронный таймер с макросом, для вызаова в main
// делает тоже самое что и выше
#[tokio::main]
async fn main() {
    use std::time;

    let duration = time::Duration::from_secs(1);

    tokio::time::sleep(duration).await;
    println!("Hello, world!");
}