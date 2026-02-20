use std::collections::LinkedList;
use std::time::Instant;

const N: usize = 1_000_000;

/// Simple xorshift pseudo-random number generator (no external crates needed)
fn xorshift(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn main() {
    let mut rng_state: u64 = 12345678901234567;

    // ── Vec ──────────────────────────────────────────────────────────────────
    let vec: Vec<u64> = (0..N).map(|_| xorshift(&mut rng_state) % 1000).collect();

    let start = Instant::now();
    let vec_sum: u64 = vec.iter().sum();
    let vec_elapsed = start.elapsed();

    // ── Linked List ──────────────────────────────────────────────────────────
    let mut list: LinkedList<u64> = LinkedList::new();
    for _ in 0..N {
        list.push_back(xorshift(&mut rng_state) % 1000);
    }

    let start = Instant::now();
    let list_sum: u64 = list.iter().sum();
    let list_elapsed = start.elapsed();

    // ── Results ───────────────────────────────────────────────────────────────
    println!("=== Memory Layout Benchmark ({N} elements) ===\n");

    println!("Vec  (contiguous memory):");
    println!("  Sum    : {vec_sum}");
    println!("  Time   : {:?}\n", vec_elapsed);

    println!("LinkedList (scattered heap nodes):");
    println!("  Sum    : {list_sum}");
    println!("  Time   : {:?}\n", list_elapsed);

    let ratio = list_elapsed.as_secs_f64() / vec_elapsed.as_secs_f64();
    println!("LinkedList was {ratio:.2}x slower than Vec"); 
    println!("\nWhy? Vec stores elements back-to-back in memory → CPU cache loves it.");
    println!("LinkedList allocates each node separately on the heap → lots of cache misses.");
}
