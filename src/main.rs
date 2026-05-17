fn is_prime(n: u64) -> bool {
    if n < 2 { return false; } // Tal mindre end 2 er ikke primtal
    if n % 2 == 0 { return n == 2; } // 2 er det eneste lige primtal
    let mut i = 3u64;
    while i * i <= n { // Tjek kun ulige divisorer op til kvadratroden
        if n % i == 0 { return false; } // Fandt en divisor, ikke et primtal
        i += 2;
    }
    true // Ingen divisorer fundet, tallet er et primtal
}

fn main() {
    let mut max: u32 = 10_000_000; // Standard øvre grænse for primtalsberegning
    if let Some(arg) = std::env::args().nth(1) {
        if let Ok(val) = arg.parse::<u32>() {
            max = val; // Brug argument hvis angivet
        }
    }
    // Gennemgå alle tal fra 2 til max og beregn om de er primtal
    for i in 2..=max {
        is_prime(i as u64);
    }
}
