const SCENES: [&str; 5] = ["reserve", "check-in", "measure", "clean", "return"];

fn annotate(seen: u8) -> [&'static str; 5] {
    let frontier = (u8::BITS - seen.leading_zeros()) as usize;
    std::array::from_fn(|i| {
        if seen & (1 << i) != 0 {
            "observed"
        } else if i < frontier {
            "default"
        } else {
            "unresolved"
        }
    })
}

fn test() {
    for mask in 0u8..32 {
        let observed: Vec<_> = (0..5).filter(|i| (mask / 2u8.pow(*i)) % 2 == 1).collect();
        let expected = std::array::from_fn(|i| {
            let slot = i as u32;
            if observed.contains(&slot) {
                "observed"
            } else if observed.iter().any(|&j| j > slot) {
                "default"
            } else {
                "unresolved"
            }
        });
        assert_eq!(annotate(mask), expected);
    }
    println!("32 provenance comparisons passed");
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--test") {
        test();
    } else {
        for (scene, status) in SCENES.iter().zip(annotate(0b00101)) {
            println!("{scene}: {status}");
        }
    }
}
