use crossbeam::queue::ArrayQueue;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

// Add Copy and Clone traits to Message
// Copy means the type can be duplicated with a simple bitwise copy
// Clone is required by Copy and allows explicit cloning
#[repr(align(64))]
#[derive(Copy, Clone)]
struct Message {
    timestamp: u64,
    data: [u8; 56],
}

fn main() {
    println!("Starting latency benchmark...");
    
    let queue = Arc::new(ArrayQueue::<Message>::new(1000));
    
    let producer_queue = queue.clone();
    let consumer_queue = queue.clone();
    
    let consumer_handle = thread::spawn(move || {
        println!("Consumer: Starting and waiting for messages...");
        
        let mut count = 0;
        let mut total_latency = 0u64;
        let mut min_latency = u64::MAX;
        let mut max_latency = 0u64;
        
        loop {
            if let Some(msg) = consumer_queue.pop() {
                let now = rdtsc();
                let latency = now - msg.timestamp;
                
                total_latency += latency;
                min_latency = min_latency.min(latency);
                max_latency = max_latency.max(latency);
                count += 1;
                
                if count % 10000 == 0 {
                    let avg_latency = total_latency / count;
                    println!("Processed {} msgs | Avg: {} cycles | Min: {} cycles | Max: {} cycles", 
                             count, avg_latency, min_latency, max_latency);
                }
                
                if count >= 100000 {
                    println!("\n=== Final Results ===");
                    println!("Total messages: {}", count);
                    println!("Average latency: {} cycles", total_latency / count);
                    println!("Min latency: {} cycles", min_latency);
                    println!("Max latency: {} cycles", max_latency);
                    println!("\nTo convert cycles to nanoseconds:");
                    println!("Run: lscpu | grep MHz");
                    println!("Then divide cycles by (MHz / 1000)");
                    break;
                }
            }
        }
    });
    
    thread::sleep(Duration::from_millis(100));
    
    let producer_handle = thread::spawn(move || {
        println!("Producer: Starting to send messages...");
        
        for i in 0..100000 {
            let msg = Message {
                timestamp: rdtsc(),
                data: [0u8; 56],
            };
            
            // Now this works because Message implements Copy
            // Each iteration gets a fresh copy of msg if needed
            while producer_queue.push(msg).is_err() {
                std::hint::spin_loop();
            }
            
            if i % 1000 == 0 {
                thread::yield_now();
            }
        }
        
        println!("Producer: Finished sending all messages");
    });
    
    producer_handle.join().unwrap();
    consumer_handle.join().unwrap();
    
    println!("\nBenchmark complete!");
}

#[inline(always)]
fn rdtsc() -> u64 {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        std::arch::x86_64::_rdtsc()
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        use std::time::Instant;
        static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        let start = START.get_or_init(|| Instant::now());
        start.elapsed().as_nanos() as u64
    }
}
