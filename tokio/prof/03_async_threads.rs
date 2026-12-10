// Конкурентность и праллелизм с async

/*
Tokio позволяет задавать количество рабочих потоков, но какие еменно потоки исползовать для каждой задачи, будет решать среда выполнения.

конкуренция может обрабатываться в коде тремя способами:
- порождение задач tokio::task::spawn();
- обьединение нисколких фьючерсов, ч макросом tokio::join!(...), или метода futures::future::join_all();
- исползование макроса tokio::select(...), позволяет выстраивать ожидание из несколких кокурентных ветвей кода
 */

// пример асинхронной конкурентности и параллелизма
// std::thread::sleep() бокирующий метод, здесь для демонстрации
// здесь блокирующее бездецчтвие и дейстия в main практически будут выполнятся почти последователно, задача за задачей в тестах 1 и 2
async fn sleep_1s_blocking(task: &str) {
    use std::{thread, time::Duration};
    println!("Entering sleep_1s_blocking({task})");
    thread::sleep(Duration::from_secs(1));
    println!("Returning from sleep_1s_blocking({task})");
}

// не бокирующая верси, здесть последователности в выполнении задач не будет для тестов 2 и 3
async fn sleep_1s_nonblocking(task: &str){
    use tokio::time::{sleep, Duration};
    println!("Entering sleep_1s_nonblocking({task})");
    sleep(Duration::from_secs(1)).await;
    println!("Returning from sleep_1s_nonblocking({task})");
}

// Tokio явно настраивается на два рабочих потока
#[tokio::main(flavor = "multy_thread", worker_threads = 2)]
async fn main(){
    println!("Test 1: вызов без конкурентности и параллелизма");
    sleep_1s_blocking("Task 1").await;
    sleep_1s_blocking("Task 2").await;

    println!("Test 2: вызов с конкурентностью");
    tokio::join!(
        sleep_1s_blocking("Task 3"),
        sleep_1s_blocking("Task 4")
    );

    println!("Test 3: вызов с параллелизмом, через порождение");
    tokio::join!(
        tokio::spawn(sleep_1s_blocking("Task 5")),
        tokio::spawn(sleep_1s_blocking("Task 6"))
    );    
}