# Zero-I/O Streaming Platform - Proof of Concept

## Overview

This repository contains a minimal proof of concept demonstrating the core technology behind a next-generation streaming platform designed for ultra-low latency message routing. The project explores whether lock-free shared memory data structures combined with modern CPU instructions can achieve sub-microsecond message passing latency, which would represent a significant advancement over existing streaming platforms.

The proof of concept validates the fundamental architectural approach of using zero-input-output design principles, where messages are routed through memory without any disk operations or blocking system calls. This stands in contrast to traditional streaming platforms like Apache Kafka, which prioritize durability and distributed coordination at the cost of higher latency.

## Motivation

Current streaming platforms serve many use cases well, but struggle to meet the demands of latency-sensitive applications. High-frequency trading systems require message routing in microseconds rather than milliseconds. Internet of Things deployments need to handle millions of messages per second from sensors while maintaining real-time responsiveness. Kubernetes monitoring requires instant visibility into cluster state without delays that could mask critical issues.

These use cases share a common characteristic: recent data holds far more value than historical data, and the ability to act on information immediately outweighs the need for long-term storage. A streaming platform optimized for these scenarios can make different architectural trade-offs than general-purpose systems, prioritizing speed over durability and enabling new classes of applications.

## Technical Approach

The proof of concept implements a single-producer single-consumer message passing system using a lock-free ring buffer from the crossbeam library. Messages consist of a timestamp and a small data payload, aligned to cache line boundaries to prevent false sharing between CPU cores. The producer thread continuously generates messages and pushes them into the shared queue, while the consumer thread spins in a tight loop polling for new messages.

Latency measurement uses the RDTSC instruction, which reads the CPU's hardware timestamp counter directly without involving the operating system. This provides nanosecond-precision timing with minimal overhead, allowing accurate measurement of the time elapsed between message creation and consumption. The timestamp counter increments with every CPU cycle, making it ideal for measuring operations that complete in microseconds or even nanoseconds.

The implementation deliberately avoids any blocking operations or system calls in the hot path. Both threads run continuously without sleeping, a technique called busy waiting or spinning. While this consumes more CPU resources than allowing threads to sleep when idle, it eliminates the latency introduced by operating system scheduler wake-up times, which can add milliseconds of delay.

## Benchmark Results

Testing was performed on a system with an Intel Xeon processor capable of running at 5184 MHz maximum frequency. Initial benchmarks with CPU frequency scaling enabled showed average latency of approximately one thousand cycles per message. After configuring the CPU governor to performance mode to maintain constant maximum frequency, latency improved dramatically.

The final benchmark results after optimization demonstrated the following performance characteristics:

**Average latency: 493 CPU cycles (approximately 95 nanoseconds)**

**Minimum latency: 109 CPU cycles (approximately 21 nanoseconds)**

**Maximum latency: 111,435 cycles (approximately 21 microseconds)**

These measurements were collected across one hundred thousand messages, with the average latency showing steady improvement throughout the test as CPU caches warmed up and the processor learned memory access patterns. The minimum latency of one hundred nine cycles represents the best-case scenario where everything aligns perfectly: the message is already in the CPU cache, no interrupts occur, and the consumer thread is actively polling at the exact moment the producer publishes.

The maximum latency spike, while two hundred times higher than average, occurred only once during the entire test run. This spike likely resulted from an operating system interrupt or scheduler preemption, which are unavoidable on a general-purpose Linux system without additional kernel configuration for real-time behavior.

## Performance Context

To understand the significance of these results, comparison with existing streaming platforms provides useful context. Apache Kafka, the most widely deployed streaming platform, typically achieves end-to-end latency between two and ten milliseconds in production environments. The proof of concept demonstrates message passing latency approximately twenty thousand to one hundred thousand times faster than Kafka for the core routing operation.

Even systems specifically designed for low latency cannot match these numbers. Redis Streams operating in memory-only mode typically shows latencies around one hundred microseconds, roughly one thousand times slower than this proof of concept. NATS, which explicitly optimizes for speed, achieves latencies in the five to fifty microsecond range, still at least fifty times slower than the demonstrated results.

The only systems that achieve comparable performance are specialized shared memory messaging libraries like Chronicle Queue and LMAX Disruptor, which are used in high-frequency trading and cost significant licensing fees. These systems employ similar architectural principles: lock-free data structures, busy waiting, and careful attention to CPU cache behavior.

## Technical Details

### Cache Line Alignment

The message structure includes a representation attribute that aligns it to sixty-four byte boundaries, matching the cache line size of modern x86 processors. When multiple threads access different variables that happen to share the same cache line, they can interfere with each other through a phenomenon called false sharing. Each time one thread modifies data in a cache line, that entire cache line must be invalidated in other CPU cores, even if those cores are accessing completely different variables within the same cache line. By ensuring messages align to cache line boundaries, the implementation avoids this performance pitfall.

### CPU Frequency Scaling

Modern processors adjust their operating frequency dynamically to balance performance against power consumption. While beneficial for typical workloads, frequency scaling introduces significant latency variance in high-performance applications. When the CPU runs at reduced frequency, every operation takes more clock cycles to complete, directly increasing message latency. Additionally, the transitions between frequency states introduce unpredictable delays.

Configuring the CPU governor to performance mode ensures the processor maintains maximum frequency constantly. This configuration consumes more power but provides consistent, predictable performance. The benchmark results clearly demonstrate the impact: average latency dropped from over one thousand cycles to under five hundred cycles simply by eliminating frequency scaling.

### Busy Waiting Trade-offs

The consumer thread implementation uses a tight polling loop rather than blocking operations like condition variables or channels. This design choice trades CPU utilization for latency. A blocked thread might wait milliseconds for the operating system scheduler to wake it after new data arrives, whereas a spinning thread can react within nanoseconds. For applications where low latency justifies the resource cost, busy waiting provides substantial benefits.

In a production system, this approach requires careful resource management. Spinning threads should be pinned to dedicated CPU cores using CPU affinity settings, preventing them from interfering with other processes. On systems with limited CPU resources, hybrid approaches might combine spinning for a short period with blocking operations as a fallback, balancing latency against resource efficiency.

## Future Development

This proof of concept validates the fundamental technology but represents only the first step toward a complete streaming platform. Several major components require development before the system can handle real workloads.

The current implementation operates entirely within a single process using shared memory. Network communication capabilities are essential for distributed systems, and integration with eBPF (Extended Berkeley Packet Filter) can provide kernel-level packet routing with minimal overhead. eBPF programs running in the kernel can classify and route network packets to appropriate streams without data crossing the user-space boundary, maintaining low latency even when messages traverse networks.

Multiple independent streams with different characteristics will allow the platform to serve diverse use cases simultaneously. High-frequency trading messages might route through dedicated streams with isolated CPU cores and strict latency guarantees, while bulk IoT data might flow through separate streams optimized for throughput over latency. The ability to configure these streams independently provides flexibility that monolithic platforms cannot match.

Monitoring and observability infrastructure will enable operators to understand system behavior in production. Metrics tracking latency percentiles, throughput rates, queue depths, and consumer lag provide visibility into performance characteristics. The challenge lies in implementing monitoring without adding latency to the hot path, possibly through separate observability streams that consume metrics asynchronously.

Replication and high availability mechanisms will address reliability concerns. While the zero-input-output design intentionally sacrifices durability for speed, users may want optional replication to remote nodes for fault tolerance. RDMA (Remote Direct Memory Access) technology could enable nanosecond-latency replication to backup nodes, providing redundancy without the millisecond delays of traditional network protocols.

## Target Use Cases

The architectural decisions embodied in this proof of concept align well with specific application domains where the trade-offs make sense.

High-frequency trading systems value every microsecond because market data becomes stale rapidly and trading opportunities disappear in microseconds. The ability to route market data updates and execute orders with sub-microsecond latency provides competitive advantages worth significant investment. These systems typically run on dedicated hardware with specialized configurations, making the busy-waiting and CPU isolation requirements acceptable.

Internet of Things deployments generate massive volumes of sensor data that feeds into real-time analytics and control systems. A factory with thousands of sensors might generate millions of readings per second, all requiring aggregation and analysis with minimal delay to enable immediate response to anomalies. The platform's ability to handle high message rates with consistent low latency suits these requirements well, particularly when combined with in-stream aggregation capabilities to reduce data volume.

Kubernetes monitoring needs instant visibility into cluster state to support autoscaling decisions, anomaly detection, and incident response. Traditional monitoring systems introduce delays between when events occur and when dashboards update, potentially masking problems until they escalate. A streaming platform with sub-millisecond latency enables truly real-time dashboards and alerting, though integration with durable storage remains necessary for historical analysis and debugging.

## Requirements and Setup

The proof of concept requires a Linux system with a modern kernel supporting the RDTSC instruction on x86-64 architectures. Ubuntu 24.04 LTS provides a suitable environment with kernel 6.8 or newer. The Rust toolchain must be installed, along with the crossbeam library for lock-free data structures.

Building and running the benchmark requires the following steps:

First, ensure the system has Rust installed. The official installation method downloads and configures the Rust toolchain automatically. Once Rust is available, clone this repository and navigate to the project directory.

Compiling in release mode enables critical optimizations that significantly impact performance. Debug builds include bounds checking and disable inlining, which can increase latency by factors of two to five. The release flag instructs the compiler to apply aggressive optimizations including function inlining, loop unrolling, and vectorization where possible.

For optimal results, configure the CPU governor to performance mode before running benchmarks. This requires root privileges and affects all CPU cores. The change persists until the system reboots or the governor is manually reset. After completing benchmarks, consider returning the governor to its default setting to conserve power.

Running the benchmark produces periodic progress reports showing average, minimum, and maximum latency in CPU cycles. To convert cycles to time units, divide the cycle count by the CPU frequency in megahertz, then divide by one thousand to obtain nanoseconds. A CPU running at 5000 MHz processes five cycles per nanosecond, so 500 cycles equals 100 nanoseconds.

## Limitations and Considerations

This proof of concept intentionally simplifies many aspects of a production streaming system to focus on validating the core latency characteristics. Several important limitations should be understood when interpreting these results.

The implementation provides no durability guarantees whatsoever. Messages exist only in volatile memory and disappear if the process crashes or the system loses power. Applications requiring reliable message delivery or the ability to replay historical data need additional mechanisms, whether through optional asynchronous archival to persistent storage or replication to other nodes.

The single-producer single-consumer design represents the simplest possible configuration. Real streaming platforms must handle multiple concurrent producers and consumers, introducing coordination challenges and potential contention. Lock-free multi-producer multi-consumer queues exist but involve greater complexity and typically show higher latency than the SPSC case demonstrated here.

Resource consumption through busy waiting makes this approach unsuitable for systems with limited CPU availability or where efficiency matters more than latency. A spinning thread consumes an entire CPU core even when no messages are flowing, which may be acceptable for dedicated streaming hardware but wasteful in shared environments. Hybrid approaches that spin for a short timeout before falling back to blocking can balance these concerns.

The benchmark measures only the message passing mechanism itself, excluding serialization, network communication, and other real-world overheads. Adding these components will increase end-to-end latency, though the fundamental advantage of the zero-input-output architecture should persist even as absolute numbers rise.

## Conclusion

This proof of concept successfully demonstrates that sub-microsecond message routing is achievable using lock-free shared memory data structures and modern CPU instructions. The measured latency of approximately ninety-five nanoseconds average and twenty-one nanoseconds minimum represents performance competitive with specialized financial trading systems and orders of magnitude better than general-purpose streaming platforms.

These results validate the architectural approach and provide confidence that building a complete streaming platform based on these principles can deliver meaningful performance advantages for latency-sensitive applications. The path forward involves expanding from this minimal proof of concept to a full-featured system while preserving the fundamental design choices that enable such exceptional performance.

The project aims to fill a gap in the streaming platform landscape between general-purpose systems like Kafka that prioritize durability and distributed consensus, and specialized low-latency libraries that sacrifice generality for speed. By making ultra-low latency accessible through a familiar streaming platform API, the goal is to enable new classes of real-time applications that current technology cannot adequately support.
