const OUT_OF_FUNC_VARIABLE: i32 = 123;

fn main() {
    let mut x = 5;
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");
    println!("Three hours in seconds = {THREE_HOURS_IN_SECONDS}");
    println!("Global variable: {OUT_OF_FUNC_VARIABLE}\n");

    let y = 5;
    let y = y+1;
    {
        let y = y*2;
        println!("The value of y in the inner scope is: {y}")
    }

    println!("The value of y is: {y}\n");

    let spaces = "   ";
    let spaces = spaces.len();
    println!("spaces: {spaces}\n");

    let a = plus_one(5);
    println!("The value of a is: {a}\n");

    let number = 2;

    branches(number);
    divisible(number);

    let condition = true;
    let number = if condition {5} else {6};

    println!("\nThe value of number is: {number}\n");

    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter % 2 == 0 {
            if counter == 10 {
                break counter;
            }
            println!("Current counter: {counter}");
            continue;
        } else {
            println!("AGAIN!");
        }
    };

    println!("The result is {result}\n");

    disambiguating();
    count_down();
    fah_to_cels(68);
    cels_to_fah(20.0);

    let num = 10;
    let fibo_num = fibonacci(num);
    println!("Rank:{num} = {fibo_num}")
}

fn plus_one(x: i32) -> i32 {
    x + 1
}

fn branches(number: i32) {
    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }
}

 fn divisible(number: i32) {
    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }
 }

 fn disambiguating() {
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}\n")
 }

 fn count_down() {
    for number in (1..4).rev() {
        println!("{number}!");
    }
    println!("LIFTOFF!!!\n");
 }

 fn fah_to_cels(temp: i32) {
    let temp = (temp - 32) * 5 / 9;
    println!("{temp} Celsius");
 }

 fn cels_to_fah(temp: f32) {
    let temp = (temp * 1.8) + 32.0;
    println!("{temp} Fahrenheit\n");
 }

 fn fibonacci(n: i32) -> i32{
    if n <= 0 { return 0; }
    if n == 1{ return 1; }

    let (mut a, mut b, mut i) = (0, 1, 2);

    while i <= n {
        let next = a + b;
        a = b;
        b = next;
        i+=1;
    }

    return b;
 }
