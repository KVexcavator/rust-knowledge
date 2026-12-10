//Смешивание синхронного и асинхронного кода
/*
Для вызова синхроного кода из асинхронного котекста
tokio::task::spawn_blocking()
принимает функцию и возвращает Future
*/
use tokio::io::{self, AsyncWriteExt};

async fn write_file(filename: &str) -> oi::Result<()> {
    let mut f = tokio::fs::File::create(filename).await?;
    f.write(b"Hello, file").await?;
    f.flush().await?;

    Ok(())
}

fn read_file(filename: &str) -> io::Result<String> {
    std::fs::read_to_string(filename)
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let filename = "mixed-sync-asunc.txt";
    write_file(filename).await?;

    // ?? потомучто результат возвращает как spawn_blocking так и read_file
    let contents = tokio::task::spawn_blocking(|| read_file(filename)).await??;

    println!("File contents: {}", contents);

    tokio::fs::remove_file(filename).await?;

    Ok(())
}