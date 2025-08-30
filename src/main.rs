use std::io;

fn main() {
    println!("Welcome to this Prime Factor Calculator");
    println!("Please enter the number that you would like to be factorised");
    
    // Get user input
    let mut original = String::new();
    io::stdin().read_line(&mut original).unwrap();
    let num = original.trim().parse::<u64>().unwrap_or_else(|_| {
        panic!("Please enter a valid number");
    });

    // Factorise the number 
    let factors = prime_factors(num);

    // Format the output 
    let output: String = factors.iter()
        .map(|f| f.to_string())
        .collect::<Vec<String>>()
        .join(" x ");
    println!("The prime factors of {} are: {}", num, output);
}

// Function to calculate prime factors
fn prime_factors(mut n: u64) -> Vec<u64> {
    let mut factors = Vec::new();
    let mut divisor = 2;

    while divisor * divisor <= n {
        while n % divisor == 0 {
            factors.push(divisor);
            n /= divisor;
        }
        divisor += 1;
    }
    if n > 1 {
        factors.push(n);
    }
    factors
}
