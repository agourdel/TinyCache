use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::time::{Duration, Instant};


use tinycache::{ConfigCache, IndexesBuilder, TinyCache, EvictionPolicy, EvictionConfig, EvictionEffort};

#[derive(Clone)]
struct BenchItem {
    key: String,
    _value: u64,
}

fn rss_bytes() -> Option<u64> {
    // Parse /proc/self/status and extract VmRSS (kB)
    let f = File::open("/proc/self/status").ok()?;
    let reader = BufReader::new(f);
    for line in reader.lines().flatten() {
        if line.starts_with("VmRSS:") {
            // Format: VmRSS:   123456 kB
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                if let Ok(kb) = parts[1].parse::<u64>() {
                    return Some(kb * 1024);
                }
            }
        }
    }
    None
}

#[inline]
fn xorshift64(mut x: u64) -> u64 {
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    x
}

fn gen_items(n: usize, seed: u64) -> Vec<BenchItem> {
    let mut items = Vec::with_capacity(n);
    let mut x = seed;
    for i in 0..n as u64 {
        x = xorshift64(x ^ i);
        let key = format!("k{:016x}{:016x}", i, x);
        let _value = x;
        items.push(BenchItem { key, _value });
    }
    items
}

fn avg_duration_nanos(total: Duration, count: usize) -> u128 {
    if count == 0 { return 0; }
    total.as_nanos() / (count as u128)
}

fn ensure_dir(path: &str) -> std::io::Result<()> {
    if !Path::new(path).exists() {
        fs::create_dir_all(path)?;
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    // CSV output
    let out_dir = "benchmarks";
    ensure_dir(out_dir)?;
    let csv_path = format!("{}/naive_benchmark_results.csv", out_dir);
    let mut csv = File::create(&csv_path)?;
    writeln!(csv, "eviction_policy, size_max cache, nb_items, mem_bytes, avg_insert_ns, max_insert_ns, avg_get_ns, avg_consume_ns")?;

    // Benchmark parameters
    let start: usize = 100_000;
    let end: usize = 1_000_000;
    let step: usize = 100_000;
    let nb_ops: usize = 5_000; // 5000 GET operations && 5000 Consume operation && 5000 Insert
 

    let max_size_cache = 1_000_000;

    for policy in EvictionPolicy::all_policies() {

        let eviction_config = EvictionConfig { policy: policy, effort: EvictionEffort::Tenth, ttl_seconds: 0 };
        let config = ConfigCache::new(max_size_cache, true, eviction_config);
       
        let mut builder = IndexesBuilder::<BenchItem>::new();
        builder.set_main_index(|it: &BenchItem| it.key.clone());

        let mut cache = TinyCache::<BenchItem>::new_naive_cache(config, builder);

         // Loop sizes
        
        for n in (start..=end).step_by(step) {
            
            let mem_before_insert_0 = rss_bytes().unwrap_or(0);

            let items = gen_items(n, 0x9e3779b97f4a7c15);
            let keys : Vec<&str> = items.iter().take(nb_ops*2).map(|it| it.key.as_str()).collect();
            
            let mut insert_total = Duration::ZERO;
            let mut max_insert = Duration::ZERO;

            let mem_before_insert = rss_bytes().unwrap_or(0);
            let mem_to_delete = mem_before_insert.saturating_sub(mem_before_insert_0);

            for it in &items {
                let t0 = Instant::now();
                cache.insert(it);
                let dt = t0.elapsed();
                insert_total += dt;
                if dt > max_insert { max_insert = dt; }
            }
            let after_mem = rss_bytes().unwrap_or(mem_before_insert);
            let mem_delta = after_mem.saturating_sub(mem_to_delete);

            let insert_avg_ns = avg_duration_nanos(insert_total, n);
            
            let t_get0 = Instant::now();
            let mut hits = 0usize;
            for k in keys.iter().take(nb_ops) {
                if cache.get(k).is_some() { hits += 1; }
            }
            let get_total = t_get0.elapsed();
            let get_avg_ns = avg_duration_nanos(get_total, hits);

            let t_consume0 = Instant::now();
            let mut consumed = 0usize;
            for k in keys.iter().skip(nb_ops).take(nb_ops) {
                if cache.consume(k).is_some() { consumed += 1; }    
            }
            let consume_total = t_consume0.elapsed();
            let consume_avg_ns = avg_duration_nanos(consume_total, consumed);

            //writeln!(csv, "eviction_policy, size_max cache, nb_items, mem_bytes, avg_insert_ns, max_insert_ns, avg_get_ns, avg_consume_ns")?;
            writeln!(csv, "{},{},{},{},{},{},{},{}",
            policy, 
            max_size_cache,
            n, 
            mem_delta, 
            insert_avg_ns, 
            max_insert.as_nanos(), 
            get_avg_ns, 
            consume_avg_ns
            )?;
            csv.flush()?;
            

        }

        drop(cache);
    }    

    println!("Benchmark finished. Results written to {}", csv_path);
    Ok(())
}
