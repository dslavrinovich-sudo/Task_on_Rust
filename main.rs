use std::net::{TcpStream, SocketAddr, IpAddr, Ipv4Addr};
use std::time::Duration;
use std::thread;
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}, mpsc};

fn scan_tcp_port(ip: IpAddr, port: u16) -> bool {
    let addr = SocketAddr::new(ip, port);
    match TcpStream::connect_timeout(&addr, Duration::from_millis(100)) {
        Ok(_) => true,
        Err(_) => false,
    }
}

fn main() {

    let target_ip = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1));

    const MAX_PORT: usize = 65535;
    let port_counter = Arc::new(AtomicUsize::new(1));
    let (tx, rx) = mpsc::channel();

    let num_threads = 1000;
    let mut thread_handles = Vec::new();

    println!("Запуск TCP сканирования для {}...", target_ip);
    println!("Диапазон портов: 1-65535 (все порты)");
    println!("Потоков: {}, Таймаут: 100ms", num_threads);
    println!("Ожидайте результаты...\n");

    for _ in 0..num_threads {
        let counter = Arc::clone(&port_counter);
        let tx_clone = tx.clone();

        let handle = thread::spawn(move || {
            loop {
                let current = counter.fetch_add(1, Ordering::Relaxed);
                
                if current > MAX_PORT {
                    break;
                }
                
                let port = current as u16;
                
                if port == 0 {
                    continue;
                }

                if scan_tcp_port(target_ip, port) {
                    let _ = tx_clone.send(port);
                }
            }
        });
        thread_handles.push(handle);
    }

    drop(tx);

    // Собираем результаты (ждем пока все потоки завершатся)
    let mut open_ports: Vec<u16> = Vec::new();
    for port in rx {
        open_ports.push(port);
    }

    // Сортируем и удаляем дубликаты
    open_ports.sort_unstable();
    open_ports.dedup();

    // Выводим уникальные открытые порты
    for port in &open_ports {
        println!("[+] Порт {} [TCP] открыт", port);
    }

    for handle in thread_handles {
        let _ = handle.join();
    }

    println!("\n Сканирование завершено.");
    println!("Всего найдено открытых портов: {}", open_ports.len());
}