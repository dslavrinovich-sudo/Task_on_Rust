use std::net::TcpListener;

fn main() {
    println!("Запускаем тестовый TCP-сервер на порту 80...");
    // Занимаем (открываем) порт 8080 на локальном компьютере
    let _listener = TcpListener::bind("127.0.0.1:80").unwrap();

    println!("Порт 80 успешно открыт! Нажмите Ctrl+C для закрытия.");
    // Заставляем программу спать вечно, чтобы порт оставался открытым
    std::thread::sleep(std::time::Duration::from_secs(999999));
}